import Combine
import Foundation

/// Meshy prices used to show an estimate before a paid request. The API
/// gives no estimate: these come from https://docs.meshy.ai/en/api/pricing,
/// read on the date below, and may have changed since.
public enum MeshyPricing {
    public static let readOn = "2026-12-01"
    /// Text to 3D preview with meshy-6-lite: a mesh without texture.
    public static let textPreviewLite = 5
    /// Text to 3D refine, 2K textures.
    public static let textRefine2K = 10
}

/// One Text to 3D generation, followed without blocking Studio: preview,
/// then textures if asked, then the download and a look at the file.
@MainActor
public final class MeshyGeneration: ObservableObject {
    public enum State: Equatable, Sendable {
        case idle
        case queued(position: Int?)
        case generating(progress: Int)
        case texturing(progress: Int)
        case downloading
        case completed(file: URL, report: GLBReport)
        case failed(String)
        case cancelled

        public var isRunning: Bool {
            switch self {
            case .queued, .generating, .texturing, .downloading: true
            default: false
            }
        }
    }

    /// The model used for the first trials: the cheapest one.
    public static let aiModel = "meshy-6-lite"

    @Published public private(set) var state: State = .idle
    /// Ids of the Meshy tasks, shown so that a paid result is never lost.
    @Published public private(set) var taskIDs: [String] = []
    @Published public private(set) var credits = 0

    private let keyStore: APIKeyStore
    private let folder: URL
    private let makeClient: @Sendable (String) -> MeshyClient
    private let pollInterval: Double
    private var job: Task<Void, Never>?

    /// `folder` keeps the downloaded files. `pollInterval` is the pause
    /// between two looks at a task when Meshy does not ask for another.
    public init(
        keyStore: APIKeyStore, folder: URL, pollInterval: Double = 5,
        makeClient: @escaping @Sendable (String) -> MeshyClient = { MeshyClient(key: $0) }
    ) {
        self.keyStore = keyStore
        self.folder = folder
        self.pollInterval = pollInterval
        self.makeClient = makeClient
    }

    /// Where Hydro Studio keeps generated files until they are imported.
    public static var defaultFolder: URL {
        FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Hydro Studio/Generated", isDirectory: true)
    }

    /// Starts a generation. The caller has already had the user confirm the cost.
    public func start(prompt: String, textured: Bool) {
        guard !state.isRunning else { return }
        let key: String?
        do { key = try keyStore.read() } catch {
            state = .failed(error.localizedDescription)
            return
        }
        guard let key, !key.isEmpty else {
            state = .failed("No Meshy API key. Add one in Settings > Integrations.")
            return
        }
        let client = makeClient(key)
        taskIDs = []
        credits = 0
        state = .queued(position: nil)
        job = Task { [weak self] in await self?.run(client: client, prompt: prompt, textured: textured) }
    }

    /// Stops following. A task already running at Meshy keeps going and its
    /// credits are spent: Meshy only refunds a task still in the queue.
    public func cancel() {
        guard state.isRunning else { return }
        job?.cancel()
        job = nil
        state = .cancelled
    }

    private func run(client: MeshyClient, prompt: String, textured: Bool) async {
        do {
            let preview = try await client.createTextPreview(prompt: prompt, aiModel: Self.aiModel)
            taskIDs.append(preview)
            var done = try await follow(client: client, id: preview, texturing: false)
            if textured {
                let refine = try await client.createTextRefine(previewTaskID: preview, aiModel: Self.aiModel)
                taskIDs.append(refine)
                done = try await follow(client: client, id: refine, texturing: true)
            }
            guard let url = done.glbURL else { throw MeshyError.unreadableAnswer }
            state = .downloading
            let file = folder.appendingPathComponent("\(done.id).glb")
            try await client.download(url, to: file)
            let report = try GLBInspector.inspect(file)
            state = .completed(file: file, report: report)
        } catch is CancellationError {
            return
        } catch {
            if Task.isCancelled { return }
            state = .failed(error.localizedDescription)
        }
    }

    /// Looks at a task until it is done. Looking is free, so a lost answer
    /// is simply asked again; only a failed task ends it.
    private func follow(client: MeshyClient, id: String, texturing: Bool) async throws -> MeshyTask {
        let deadline = Date().addingTimeInterval(3600)
        while true {
            try Task.checkCancellation()
            var wait = pollInterval
            do {
                let task = try await client.textTask(id)
                switch task.status {
                case .pending:
                    state = .queued(position: task.precedingTasks)
                case .inProgress:
                    let progress = task.progress ?? 0
                    state = texturing ? .texturing(progress: progress) : .generating(progress: progress)
                case .succeeded:
                    credits += task.consumedCredits ?? 0
                    return task
                case .failed:
                    throw MeshyError.refused(status: 0, message: task.taskError?.message ?? "the task failed (credits are refunded)")
                case .canceled:
                    throw MeshyError.refused(status: 0, message: "the task was canceled at Meshy")
                }
            } catch MeshyError.rateLimited(let retryAfter, _) {
                wait = max(retryAfter ?? pollInterval, pollInterval)
            } catch MeshyError.network, MeshyError.server {
                wait = pollInterval
            }
            guard Date() < deadline else {
                throw MeshyError.network("no result after an hour; the task \(id) may still finish at Meshy")
            }
            try await Task.sleep(for: .seconds(wait))
        }
    }
}
