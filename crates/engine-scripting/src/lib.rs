//! Embedded JavaScript VM (QuickJS through `rquickjs`).
//!
//! M0 scope: evaluate plain JS, call a global function, enforce a CPU budget
//! per call and a memory ceiling for the whole VM. The gameplay bindings and
//! the TypeScript pipeline arrive with M2.
//!
//! The limits protect the editor against buggy scripts. They are not a
//! security sandbox for hostile code.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rquickjs::{CatchResultExt, CaughtError, Coerced, Context, Function, Runtime};

/// Limits applied to one VM.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VmLimits {
    /// Heap ceiling in bytes for the whole VM.
    pub memory_bytes: usize,
    /// Wall-clock budget for a single `eval` or `call`.
    pub call_timeout: Duration,
}

impl Default for VmLimits {
    fn default() -> Self {
        Self {
            memory_bytes: 32 * 1024 * 1024,
            call_timeout: Duration::from_millis(50),
        }
    }
}

/// Why a script call failed.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptError {
    /// The call ran past its budget and was interrupted.
    Timeout { budget: Duration },
    /// The VM hit its memory ceiling.
    OutOfMemory,
    /// The script threw. Holds the message and, when available, the stack.
    Exception(String),
    /// The host could not set up or talk to the VM.
    Host(String),
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout { budget } => {
                write!(f, "script interrupted after {} ms", budget.as_millis())
            }
            Self::OutOfMemory => write!(f, "script exceeded the VM memory limit"),
            Self::Exception(message) => write!(f, "script exception: {message}"),
            Self::Host(message) => write!(f, "script host error: {message}"),
        }
    }
}

impl std::error::Error for ScriptError {}

/// State shared with the interrupt handler.
#[derive(Default)]
struct Watchdog {
    deadline: Cell<Option<Instant>>,
    fired: Cell<bool>,
}

/// One JavaScript VM. Not `Send`: keep it on the thread that created it.
pub struct ScriptVm {
    // `context` must drop before `runtime`; fields drop in declaration order.
    context: Context,
    runtime: Runtime,
    limits: VmLimits,
    watchdog: Rc<Watchdog>,
    logs: Rc<RefCell<Vec<String>>>,
}

impl ScriptVm {
    /// Creates a VM with a global `log(message)` function.
    pub fn new(limits: VmLimits) -> Result<Self, ScriptError> {
        let runtime = Runtime::new().map_err(host)?;
        runtime.set_memory_limit(limits.memory_bytes);

        let watchdog = Rc::new(Watchdog::default());
        let handler_state = Rc::clone(&watchdog);
        runtime.set_interrupt_handler(Some(Box::new(move || match handler_state.deadline.get() {
            Some(deadline) if Instant::now() >= deadline => {
                handler_state.fired.set(true);
                true
            }
            _ => false,
        })));

        let context = Context::full(&runtime).map_err(host)?;
        let logs = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&logs);
        context
            .with(|ctx| {
                let log = Function::new(ctx.clone(), move |message: Coerced<String>| {
                    sink.borrow_mut().push(message.0);
                })?;
                ctx.globals().set("log", log)
            })
            .map_err(host)?;

        Ok(Self {
            context,
            runtime,
            limits,
            watchdog,
            logs,
        })
    }

    pub fn limits(&self) -> VmLimits {
        self.limits
    }

    /// Bytes currently allocated by the VM.
    pub fn memory_used(&self) -> usize {
        usize::try_from(self.runtime.memory_usage().memory_used_size).unwrap_or(0)
    }

    /// Returns and clears the messages written with `log()`.
    pub fn take_logs(&self) -> Vec<String> {
        std::mem::take(&mut *self.logs.borrow_mut())
    }

    /// Evaluates a script and returns its completion value as text.
    pub fn eval(&self, source: &str) -> Result<String, ScriptError> {
        self.guarded(|ctx| ctx.eval::<Coerced<String>, _>(source).map(|v| v.0))
    }

    /// Calls a global function taking one number and returning a number.
    pub fn call_number(&self, function: &str, argument: f64) -> Result<f64, ScriptError> {
        self.guarded(|ctx| {
            let callee: Function = ctx.globals().get(function)?;
            callee.call::<_, f64>((argument,))
        })
    }

    fn guarded<T>(
        &self,
        run: impl for<'js> FnOnce(&rquickjs::Ctx<'js>) -> rquickjs::Result<T>,
    ) -> Result<T, ScriptError> {
        self.watchdog.fired.set(false);
        self.watchdog
            .deadline
            .set(Some(Instant::now() + self.limits.call_timeout));

        let outcome = self.context.with(|ctx| {
            run(&ctx).catch(&ctx).map_err(|caught| match caught {
                CaughtError::Error(rquickjs::Error::Allocation) => ScriptError::OutOfMemory,
                CaughtError::Error(error) => ScriptError::Host(error.to_string()),
                CaughtError::Exception(exception) => {
                    let message = exception.message().unwrap_or_default();
                    match exception.stack() {
                        Some(stack) if !stack.trim().is_empty() => {
                            ScriptError::Exception(format!("{message}\n{}", stack.trim_end()))
                        }
                        _ => ScriptError::Exception(message),
                    }
                }
                // When QuickJS cannot even allocate the error object it throws
                // a bare `null`. Seen on the macOS CI runner.
                CaughtError::Value(value) if value.is_null() => ScriptError::OutOfMemory,
                CaughtError::Value(value) => ScriptError::Exception(format!("{value:?}")),
            })
        });

        self.watchdog.deadline.set(None);
        match outcome {
            Err(_) if self.watchdog.fired.get() => Err(ScriptError::Timeout {
                budget: self.limits.call_timeout,
            }),
            Err(ScriptError::Exception(message)) if message.contains("out of memory") => {
                Err(ScriptError::OutOfMemory)
            }
            other => other,
        }
    }
}

fn host(error: rquickjs::Error) -> ScriptError {
    ScriptError::Host(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vm(limits: VmLimits) -> ScriptVm {
        ScriptVm::new(limits).expect("vm")
    }

    #[test]
    fn evaluates_an_expression() {
        assert_eq!(vm(VmLimits::default()).eval("6 * 7").unwrap(), "42");
    }

    #[test]
    fn calls_a_global_function() {
        let vm = vm(VmLimits::default());
        vm.eval("function double(x) { return x * 2; }").unwrap();
        assert_eq!(vm.call_number("double", 21.0).unwrap(), 42.0);
    }

    #[test]
    fn collects_log_messages() {
        let vm = vm(VmLimits::default());
        vm.eval("log('hello'); log(3);").unwrap();
        assert_eq!(vm.take_logs(), vec!["hello".to_string(), "3".to_string()]);
        assert!(vm.take_logs().is_empty());
    }

    #[test]
    fn reports_exceptions_with_their_message() {
        let error = vm(VmLimits::default())
            .eval("throw new Error('boom')")
            .unwrap_err();
        match error {
            ScriptError::Exception(message) => assert!(message.contains("boom"), "{message}"),
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn interrupts_an_infinite_loop_and_stays_usable() {
        let budget = Duration::from_millis(20);
        let vm = vm(VmLimits {
            call_timeout: budget,
            ..VmLimits::default()
        });

        let started = Instant::now();
        let error = vm.eval("while (true) {}").unwrap_err();
        let elapsed = started.elapsed();

        assert_eq!(error, ScriptError::Timeout { budget });
        assert!(elapsed >= budget, "stopped too early: {elapsed:?}");
        assert!(
            elapsed < Duration::from_secs(2),
            "stopped too late: {elapsed:?}"
        );
        assert_eq!(vm.eval("1 + 1").unwrap(), "2");
    }

    #[test]
    fn a_script_cannot_swallow_the_interruption() {
        let vm = vm(VmLimits {
            call_timeout: Duration::from_millis(20),
            ..VmLimits::default()
        });
        let error = vm
            .eval("try { while (true) {} } catch (e) { 'swallowed' }")
            .unwrap_err();
        assert!(matches!(error, ScriptError::Timeout { .. }), "{error:?}");
    }

    #[test]
    fn enforces_the_memory_limit_and_stays_usable() {
        let vm = vm(VmLimits {
            memory_bytes: 4 * 1024 * 1024,
            call_timeout: Duration::from_secs(10),
        });
        let error = vm
            .eval("const keep = []; while (true) { keep.push(new Array(4096).fill(1)); }")
            .unwrap_err();
        assert_eq!(error, ScriptError::OutOfMemory);
        assert!(vm.memory_used() <= 4 * 1024 * 1024);
        assert_eq!(vm.eval("2 + 2").unwrap(), "4");
    }
}
