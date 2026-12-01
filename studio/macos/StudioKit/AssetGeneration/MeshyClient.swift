import Foundation

/// What can go wrong talking to Meshy, as its documentation describes it
/// (https://docs.meshy.ai/en/api/errors).
public enum MeshyError: Error, Equatable, LocalizedError {
    /// 401: missing, wrong, or not allowed for this endpoint.
    case invalidKey
    /// 402: not enough credits, or a Free plan, which cannot create tasks.
    case insufficientCredits(String)
    /// 403: moderation, plan or account restriction.
    case forbidden(String)
    /// 429: wait `retryAfter` seconds when Meshy gives it.
    case rateLimited(retryAfter: Double?, message: String)
    /// 400, 404, 409, 422: the request or its input was refused.
    case refused(status: Int, message: String)
    /// 5xx: Meshy failed on its side.
    case server(status: Int)
    /// No answer to a request that may have created a paid task. It is
    /// never sent again on its own: the user decides.
    case ambiguous(String)
    /// No answer to a request that changes nothing; it can be asked again.
    case network(String)
    case unreadableAnswer

    public var errorDescription: String? {
        switch self {
        case .invalidKey: "Meshy refused the API key. Check it in Settings > Integrations."
        case .insufficientCredits(let message):
            "Not enough Meshy credits, or a Free plan (the API needs a paid plan). \(message)"
        case .forbidden(let message): "Meshy refused the request: \(message)"
        case .rateLimited(_, let message): "Meshy asks to wait before the next request. \(message)"
        case .refused(let status, let message): "Meshy refused the request (\(status)): \(message)"
        case .server(let status): "Meshy had a problem on its side (\(status)). Try again later."
        case .ambiguous(let message):
            "No answer from Meshy after sending a paid request (\(message)). The task may exist: Hydro Studio does not send it again."
        case .network(let message): "Meshy cannot be reached: \(message)"
        case .unreadableAnswer: "Meshy sent an answer Hydro Studio cannot read."
        }
    }
}

/// A Text to 3D task, as Meshy returns it.
public struct MeshyTask: Decodable, Equatable, Sendable {
    public enum Status: String, Decodable, Sendable {
        case pending = "PENDING", inProgress = "IN_PROGRESS", succeeded = "SUCCEEDED", failed = "FAILED",
            canceled = "CANCELED"
    }

    public struct TaskError: Decodable, Equatable, Sendable {
        public let type: String?
        public let message: String?
        public let code: String?
    }

    public let id: String
    public let status: Status
    public let progress: Int?
    public let modelURLs: [String: String]?
    public let thumbnailURL: String?
    public let taskError: TaskError?
    public let consumedCredits: Int?
    public let precedingTasks: Int?

    enum CodingKeys: String, CodingKey {
        case id, status, progress
        case modelURLs = "model_urls"
        case thumbnailURL = "thumbnail_url"
        case taskError = "task_error"
        case consumedCredits = "consumed_credits"
        case precedingTasks = "preceding_tasks"
    }

    public var glbURL: URL? { modelURLs?["glb"].flatMap(URL.init(string:)) }
}

/// The Meshy API, only what Hydro Studio uses. Endpoints and fields come
/// from https://docs.meshy.ai (read on 2026-12-01).
public struct MeshyClient: Sendable {
    public static let baseURL = URL(string: "https://api.meshy.ai")!
    /// Where to learn how to create a key.
    public static let keyHelpURL = URL(string: "https://docs.meshy.ai/en/api/quick-start")!

    private let key: String
    private let session: URLSession
    private let base: URL

    public init(key: String, session: URLSession = .shared, base: URL = MeshyClient.baseURL) {
        self.key = key
        self.session = session
        self.base = base
    }

    /// `GET /openapi/v1/balance`: free. Also how a key is tested.
    public func balance() async throws -> Int {
        struct Answer: Decodable { let balance: Int }
        let data = try await send("GET", "openapi/v1/balance", paid: false)
        guard let answer = try? JSONDecoder().decode(Answer.self, from: data) else { throw MeshyError.unreadableAnswer }
        return answer.balance
    }

    /// `POST /openapi/v2/text-to-3d`, mode `preview`: a mesh without texture.
    public func createTextPreview(prompt: String, aiModel: String) async throws -> String {
        try await create(
            "openapi/v2/text-to-3d",
            ["mode": "preview", "prompt": prompt, "ai_model": aiModel, "target_formats": ["glb"]])
    }

    /// `POST /openapi/v2/text-to-3d`, mode `refine`: textures a succeeded preview.
    public func createTextRefine(previewTaskID: String, aiModel: String) async throws -> String {
        try await create(
            "openapi/v2/text-to-3d",
            ["mode": "refine", "preview_task_id": previewTaskID, "ai_model": aiModel, "target_formats": ["glb"]])
    }

    /// `GET /openapi/v2/text-to-3d/:id`.
    public func textTask(_ id: String) async throws -> MeshyTask {
        let data = try await send("GET", "openapi/v2/text-to-3d/\(id)", paid: false)
        guard let task = try? JSONDecoder().decode(MeshyTask.self, from: data) else { throw MeshyError.unreadableAnswer }
        return task
    }

    /// Downloads a file of a task (signed URL, no key needed) to `destination`.
    public func download(_ url: URL, to destination: URL) async throws {
        let (temporary, response) = try await session.download(from: url)
        guard let http = response as? HTTPURLResponse, http.statusCode == 200 else {
            throw MeshyError.refused(status: (response as? HTTPURLResponse)?.statusCode ?? 0, message: "download failed")
        }
        let files = FileManager.default
        try? files.removeItem(at: destination)
        try files.createDirectory(at: destination.deletingLastPathComponent(), withIntermediateDirectories: true)
        try files.moveItem(at: temporary, to: destination)
    }

    private func create(_ path: String, _ body: [String: Any]) async throws -> String {
        struct Answer: Decodable { let result: String }
        let data = try await send("POST", path, body: body, paid: true)
        guard let answer = try? JSONDecoder().decode(Answer.self, from: data) else { throw MeshyError.unreadableAnswer }
        return answer.result
    }

    private func send(_ method: String, _ path: String, body: [String: Any]? = nil, paid: Bool) async throws -> Data {
        var request = URLRequest(url: base.appendingPathComponent(path))
        request.httpMethod = method
        request.timeoutInterval = 60
        request.setValue("Bearer \(key)", forHTTPHeaderField: "Authorization")
        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONSerialization.data(withJSONObject: body)
        }
        let data: Data
        let response: URLResponse
        do {
            (data, response) = try await session.data(for: request)
        } catch {
            let message = (error as? URLError)?.localizedDescription ?? error.localizedDescription
            throw paid ? MeshyError.ambiguous(message) : MeshyError.network(message)
        }
        guard let http = response as? HTTPURLResponse else { throw MeshyError.unreadableAnswer }
        if (200..<300).contains(http.statusCode) { return data }
        let message = (try? JSONDecoder().decode([String: String].self, from: data))?["message"] ?? ""
        switch http.statusCode {
        case 401: throw MeshyError.invalidKey
        case 402: throw MeshyError.insufficientCredits(message)
        case 403: throw MeshyError.forbidden(message)
        case 429:
            throw MeshyError.rateLimited(
                retryAfter: http.value(forHTTPHeaderField: "Retry-After").flatMap(Double.init), message: message)
        case 500...: throw MeshyError.server(status: http.statusCode)
        default: throw MeshyError.refused(status: http.statusCode, message: message)
        }
    }
}
