import Foundation
import XCTest

@testable import StudioKit

/// A fake Meshy: answers by path, records what it was asked. No request
/// leaves the machine and no credit is spent.
final class FakeMeshy: URLProtocol, @unchecked Sendable {
    struct Answer {
        var status = 200
        var body = Data()
        var headers: [String: String] = [:]
        var fails = false
    }

    nonisolated(unsafe) static var answers: [String: [Answer]] = [:]
    nonisolated(unsafe) static var requests: [URLRequest] = []
    static let lock = NSLock()

    static func reset() {
        lock.withLock {
            answers = [:]
            requests = []
        }
    }

    static func answer(_ method: String, _ path: String, _ answer: Answer) {
        lock.withLock { answers["\(method) \(path)", default: []].append(answer) }
    }

    static func json(_ method: String, _ path: String, _ object: Any, status: Int = 200, headers: [String: String] = [:]) {
        answer(method, path, Answer(status: status, body: try! JSONSerialization.data(withJSONObject: object), headers: headers))
    }

    static var session: URLSession {
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [FakeMeshy.self]
        return URLSession(configuration: configuration)
    }

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }
    override func stopLoading() {}

    override func startLoading() {
        let key = "\(request.httpMethod ?? "GET") \(request.url?.path ?? "")"
        let answer: Answer? = Self.lock.withLock {
            Self.requests.append(request)
            guard var queue = Self.answers[key], !queue.isEmpty else { return nil }
            // The last answer of a path repeats.
            let first = queue.count > 1 ? queue.removeFirst() : queue[0]
            Self.answers[key] = queue
            return first
        }
        guard let answer, !answer.fails else {
            client?.urlProtocol(self, didFailWithError: URLError(.networkConnectionLost))
            return
        }
        let response = HTTPURLResponse(url: request.url!, statusCode: answer.status, httpVersion: "HTTP/1.1", headerFields: answer.headers)!
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: answer.body)
        client?.urlProtocolDidFinishLoading(self)
    }
}

/// A .glb made of a JSON description only, enough for the inspector.
func glb(_ description: [String: Any]) -> Data {
    var json = try! JSONSerialization.data(withJSONObject: description)
    while json.count % 4 != 0 { json.append(0x20) }
    var data = Data()
    func word(_ value: UInt32) { withUnsafeBytes(of: value.littleEndian) { data.append(contentsOf: $0) } }
    word(0x4654_6C67)
    word(2)
    word(UInt32(12 + 8 + json.count))
    word(UInt32(json.count))
    word(0x4E4F_534A)
    data.append(json)
    return data
}

final class MeshyClientTests: XCTestCase {
    override func setUp() { FakeMeshy.reset() }

    private var client: MeshyClient { MeshyClient(key: "msy_test", session: FakeMeshy.session) }

    func testTheBalanceTestsTheKeyAndSendsItAsABearerToken() async throws {
        FakeMeshy.json("GET", "/openapi/v1/balance", ["balance": 1000, "monthly_credits": 600])
        let balance = try await client.balance()
        XCTAssertEqual(balance, 1000)
        XCTAssertEqual(FakeMeshy.requests.first?.value(forHTTPHeaderField: "Authorization"), "Bearer msy_test")
    }

    func testEachDocumentedErrorHasItsMeaning() async {
        let cases: [(Int, [String: String], MeshyError)] = [
            (401, [:], .invalidKey),
            (402, [:], .insufficientCredits("no credits")),
            (403, [:], .forbidden("no credits")),
            (429, ["Retry-After": "7"], .rateLimited(retryAfter: 7, message: "no credits")),
            (404, [:], .refused(status: 404, message: "no credits")),
            (503, [:], .server(status: 503)),
        ]
        for (status, headers, expected) in cases {
            FakeMeshy.reset()
            FakeMeshy.json("GET", "/openapi/v1/balance", ["message": "no credits"], status: status, headers: headers)
            do {
                _ = try await client.balance()
                XCTFail("\(status) should fail")
            } catch {
                XCTAssertEqual(error as? MeshyError, expected, "\(status)")
            }
        }
    }

    /// A paid request without an answer may have created a task: it is
    /// reported as ambiguous and never sent twice.
    func testALostAnswerToAPaidRequestIsAmbiguousAndNotSentAgain() async {
        FakeMeshy.answer("POST", "/openapi/v2/text-to-3d", .init(fails: true))
        do {
            _ = try await client.createTextPreview(prompt: "a barrel", aiModel: "meshy-6-lite")
            XCTFail("should fail")
        } catch {
            guard case .ambiguous = error as? MeshyError else { return XCTFail("\(error)") }
        }
        XCTAssertEqual(FakeMeshy.requests.filter { $0.httpMethod == "POST" }.count, 1)
    }

    func testAPreviewSendsTheDocumentedBody() async throws {
        FakeMeshy.json("POST", "/openapi/v2/text-to-3d", ["result": "task-1"])
        let id = try await client.createTextPreview(prompt: "a barrel", aiModel: "meshy-6-lite")
        XCTAssertEqual(id, "task-1")
        let body = try XCTUnwrap(FakeMeshy.requests.first.flatMap(bodyOf))
        XCTAssertEqual(body["mode"] as? String, "preview")
        XCTAssertEqual(body["prompt"] as? String, "a barrel")
        XCTAssertEqual(body["ai_model"] as? String, "meshy-6-lite")
        XCTAssertEqual(body["target_formats"] as? [String], ["glb"])
    }
}

/// URLProtocol gets the body as a stream.
func bodyOf(_ request: URLRequest) -> [String: Any]? {
    var data = request.httpBody
    if data == nil, let stream = request.httpBodyStream {
        stream.open()
        var bytes = Data()
        var buffer = [UInt8](repeating: 0, count: 4096)
        while stream.hasBytesAvailable {
            let read = stream.read(&buffer, maxLength: buffer.count)
            if read <= 0 { break }
            bytes.append(buffer, count: read)
        }
        stream.close()
        data = bytes
    }
    return data.flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] }
}

final class GLBInspectorTests: XCTestCase {
    func testTheGemOfTheExampleIsReadWithItsSizeAndTriangles() throws {
        let repo = try XCTUnwrap(ProcessInfo.processInfo.environment["D2O_REPO_ROOT"], "run with scripts/build-studio.sh test")
        let report = try GLBInspector.inspect(
            URL(fileURLWithPath: repo).appendingPathComponent("examples/basic-scene/assets/models/gem.glb"))
        XCTAssertEqual(report.triangles, 8)
        let size = try XCTUnwrap(report.size)
        XCTAssertEqual(size.x, 1, accuracy: 1e-6)
        XCTAssertEqual(size.y, 1.6, accuracy: 1e-6)
        XCTAssertEqual(size.z, 1, accuracy: 1e-6)
        XCTAssertTrue(report.isUsable, "\(report.problems)")
    }

    private func mesh(_ extra: [String: Any]) -> [String: Any] {
        var description: [String: Any] = [
            "asset": ["version": "2.0"], "scene": 0, "scenes": [["nodes": [0]]],
            "nodes": [["mesh": 0, "scale": [2, 2, 2], "translation": [10, 0, 0]]],
            "meshes": [["primitives": [["attributes": ["POSITION": 0], "indices": 1]]]],
            "accessors": [
                ["count": 4, "type": "VEC3", "componentType": 5126, "min": [-1, 0, -1], "max": [1, 1, 1]],
                ["count": 6, "type": "SCALAR", "componentType": 5123],
            ],
        ]
        description.merge(extra) { $1 }
        return description
    }

    func testNodeTransformsScaleTheSize() throws {
        let report = try GLBInspector.inspect(glb(mesh([:])))
        XCTAssertEqual(report.triangles, 2)
        XCTAssertEqual(report.size, SIMD3(4, 2, 4))
    }

    /// What the engine would silently fail to show is said before import.
    func testJPEGTexturesCompressionAndExternalFilesAreProblems() throws {
        let report = try GLBInspector.inspect(
            glb(
                mesh([
                    "images": [["mimeType": "image/jpeg", "bufferView": 0], ["uri": "wood.png"]],
                    "extensionsRequired": ["KHR_draco_mesh_compression"],
                ])))
        XCTAssertEqual(report.imageTypes, ["image/jpeg"])
        XCTAssertFalse(report.isUsable)
        XCTAssertEqual(report.problems.count, 3, "\(report.problems)")
        XCTAssertTrue(report.problems.contains { $0.contains("image/jpeg") })
        XCTAssertTrue(report.problems.contains { $0.contains("Draco") })
        XCTAssertTrue(report.problems.contains { $0.contains("wood.png") })
    }

    func testAFileThatIsNotAGLBIsRefused() {
        XCTAssertThrowsError(try GLBInspector.inspect(Data("hello".utf8)))
    }
}

@MainActor
final class MeshyGenerationTests: XCTestCase {
    private var folder: URL!

    override func setUp() async throws {
        FakeMeshy.reset()
        folder = FileManager.default.temporaryDirectory.appendingPathComponent("hydro-generation-\(UUID().uuidString)")
    }

    override func tearDown() async throws {
        try? FileManager.default.removeItem(at: folder)
    }

    private func generation(key: String? = "msy_test") -> MeshyGeneration {
        MeshyGeneration(keyStore: InMemoryKeyStore(key), folder: folder, pollInterval: 0.01) {
            MeshyClient(key: $0, session: FakeMeshy.session)
        }
    }

    private func wait(_ generation: MeshyGeneration) async {
        for _ in 0..<500 where generation.state.isRunning || generation.state == .idle {
            try? await Task.sleep(for: .milliseconds(10))
        }
    }

    /// Shape, then textures, then the download: the file is on disk and inspected.
    func testATexturedGenerationGoesThroughEveryStateAndDownloadsTheModel() async throws {
        let repo = try XCTUnwrap(ProcessInfo.processInfo.environment["D2O_REPO_ROOT"])
        let gem = try Data(contentsOf: URL(fileURLWithPath: repo).appendingPathComponent("examples/basic-scene/assets/models/gem.glb"))
        FakeMeshy.json("POST", "/openapi/v2/text-to-3d", ["result": "preview-1"])
        FakeMeshy.json("POST", "/openapi/v2/text-to-3d", ["result": "refine-1"])
        FakeMeshy.json("GET", "/openapi/v2/text-to-3d/preview-1", ["id": "preview-1", "status": "PENDING", "preceding_tasks": 2])
        FakeMeshy.json("GET", "/openapi/v2/text-to-3d/preview-1", ["id": "preview-1", "status": "IN_PROGRESS", "progress": 40])
        FakeMeshy.json(
            "GET", "/openapi/v2/text-to-3d/preview-1",
            ["id": "preview-1", "status": "SUCCEEDED", "progress": 100, "consumed_credits": 5])
        FakeMeshy.json(
            "GET", "/openapi/v2/text-to-3d/refine-1",
            [
                "id": "refine-1", "status": "SUCCEEDED", "progress": 100, "consumed_credits": 10,
                "model_urls": ["glb": "https://assets.meshy.ai/refine-1/model.glb?Expires=1"],
            ])
        FakeMeshy.answer("GET", "/refine-1/model.glb", .init(body: gem))

        let generation = generation()
        var seen: [String] = []
        let watcher = generation.$state.sink { state in
            switch state {
            case .queued: seen.append("queued")
            case .generating: seen.append("generating")
            case .texturing: seen.append("texturing")
            case .downloading: seen.append("downloading")
            case .completed: seen.append("completed")
            default: break
            }
        }
        generation.start(prompt: "a gem", textured: true)
        await wait(generation)
        watcher.cancel()

        guard case .completed(let file, let report) = generation.state else { return XCTFail("\(generation.state)") }
        XCTAssertEqual(report.triangles, 8)
        XCTAssertTrue(FileManager.default.fileExists(atPath: file.path))
        XCTAssertEqual(generation.taskIDs, ["preview-1", "refine-1"])
        XCTAssertEqual(generation.credits, 15)
        XCTAssertEqual(Array(NSOrderedSet(array: seen)) as? [String], ["queued", "generating", "downloading", "completed"])
        // The refine asks for the preview it textures.
        let posts = FakeMeshy.requests.filter { $0.httpMethod == "POST" }.compactMap(bodyOf)
        XCTAssertEqual(posts.map { $0["mode"] as? String }, ["preview", "refine"])
        XCTAssertEqual(posts.last?["preview_task_id"] as? String, "preview-1")
    }

    func testWithoutAKeyNothingIsSent() async {
        let generation = generation(key: nil)
        generation.start(prompt: "a gem", textured: false)
        guard case .failed(let reason) = generation.state else { return XCTFail("\(generation.state)") }
        XCTAssertTrue(reason.contains("Settings"))
        XCTAssertTrue(FakeMeshy.requests.isEmpty)
    }

    /// A failed task stops the generation; Meshy refunds it.
    func testAFailedTaskEndsTheGeneration() async {
        FakeMeshy.json("POST", "/openapi/v2/text-to-3d", ["result": "preview-1"])
        FakeMeshy.json(
            "GET", "/openapi/v2/text-to-3d/preview-1",
            ["id": "preview-1", "status": "FAILED", "task_error": ["type": "invalid_input", "message": "moderation_blocked"]])
        let generation = generation()
        generation.start(prompt: "a gem", textured: true)
        await wait(generation)
        guard case .failed(let reason) = generation.state else { return XCTFail("\(generation.state)") }
        XCTAssertTrue(reason.contains("moderation_blocked"))
        XCTAssertEqual(FakeMeshy.requests.filter { $0.httpMethod == "POST" }.count, 1, "no refine after a failure")
    }
}

final class KeychainKeyStoreTests: XCTestCase {
    /// The real Keychain, under a service of its own. Skipped on CI, where
    /// the login Keychain may be locked.
    func testAKeyIsSavedReplacedReadAndRemoved() throws {
        try XCTSkipIf(ProcessInfo.processInfo.environment["CI"] != nil, "no login Keychain on CI")
        let store = KeychainKeyStore(service: "com.deedoolabs.hydro.studio.tests", account: "api-key-\(UUID().uuidString)")
        defer { try? store.delete() }
        XCTAssertNil(try store.read())
        try store.save("first")
        try store.save("second")
        XCTAssertEqual(try store.read(), "second")
        try store.delete()
        XCTAssertNil(try store.read())
    }
}
