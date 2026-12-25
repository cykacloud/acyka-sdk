// Sign in with Acyka, for an iPhone, iPad or Mac app.
//
// There is no package to add: copy this file into your project. It needs
// iOS 17.4 or macOS 14.4, and https://acyka.dev/en/native/apple says what to
// switch on in Xcode and in the console. MIT, like the rest of our libraries.

import AuthenticationServices
import CryptoKit
#if canImport(UIKit)
import UIKit
#endif

/// Asks the Acyka app, or the browser where there is no Acyka, and brings back the answer.
///
/// Keep one for the whole app, and give it every link the app is opened with:
///
///     .onOpenURL { login.handle($0) }
@MainActor
final class AcykaLogin: NSObject {
    private let clientID: String
    private let host: String
    private var asked: (question: Question, answer: CheckedContinuation<AcykaCode, any Error>)?
    private var browser: ASWebAuthenticationSession?
    private var watching: Task<Void, Never>?

    /// - Parameter host: your App URL from the console without `https://`, like `app100001.login.acyka.dev`
    init(clientID: String, host: String) {
        self.clientID = clientID
        self.host = host
    }

    /// The whole way: the question, the consent screen, the tokens.
    func signIn(scopes: [String] = ["openid", "profile"], nonce: String? = nil) async throws(AcykaLoginError) -> AcykaTokens {
        try await ask(scopes: scopes, nonce: nonce).exchange()
    }

    /// Only the code, for an app whose own server turns it into tokens.
    func ask(scopes: [String] = ["openid", "profile"], nonce: String? = nil) async throws(AcykaLoginError) -> AcykaCode {
        // the button was pressed again: the earlier question is over
        end(.failure(.cancelled))
        let question = Question(clientID: clientID, redirectURI: "https://\(host)/callback", scopes: scopes, nonce: nonce)
        do {
            return try await withCheckedThrowingContinuation { answer in
                asked = (question, answer)
                Task { await open(question) }
            }
        } catch {
            throw error as? AcykaLoginError ?? .cancelled
        }
    }

    /// `true` when the link was an answer to a sign-in, and there is nothing left for you to do with it.
    @discardableResult
    func handle(_ url: URL) -> Bool {
        guard url.scheme == "https", url.host() == host, url.path() == "/callback" else { return false }
        if let question = asked?.question { end(question.read(url)) }
        return true
    }

    private func open(_ question: Question) async {
        #if os(macOS)
        if NSWorkspace.shared.urlForApplication(toOpen: question.inApp) != nil, NSWorkspace.shared.open(question.inApp) { return }
        #else
        // A Universal Link opens Acyka and nobody else. The scheme is for a copy of
        // Acyka that a person signed with their own Apple ID: no link opens those.
        if await UIApplication.shared.open(question.address, options: [.universalLinksOnly: true]) { return watch() }
        if await UIApplication.shared.open(question.inApp) { return watch() }
        #endif
        browse(question)
    }

    /// Acyka closed by hand says nothing. Coming back without an answer is how it shows.
    private func watch() {
        #if !os(macOS)
        watching = Task { [weak self] in
            for await _ in NotificationCenter.default.notifications(named: UIApplication.didBecomeActiveNotification).map({ _ in }) {
                try? await Task.sleep(for: .seconds(1))
                if Task.isCancelled { return }
                if UIApplication.shared.applicationState == .active { self?.end(.failure(.cancelled)) }
            }
        }
        #endif
    }

    private func browse(_ question: Question) {
        let session = ASWebAuthenticationSession(url: question.address, callback: .https(host: host, path: "/callback")) { [weak self] url, error in
            // "cancelled" is also what the system says when the app is not tied to the
            // address, and only then does it give a reason
            let reason = (error as NSError?)?.localizedFailureReason
            Task { @MainActor in
                guard let self, self.asked?.question.state == question.state else { return }
                if let url { self.end(question.read(url)) }
                else if let reason { self.end(.failure(.failed("not_associated", reason))) }
                else { self.end(.failure(.cancelled)) }
            }
        }
        session.presentationContextProvider = self
        browser = session
        if !session.start() { end(.failure(.failed("no_browser", "The browser did not open."))) }
    }

    private func end(_ result: Result<AcykaCode, AcykaLoginError>) {
        watching?.cancel()
        watching = nil
        browser?.cancel()
        browser = nil
        let answer = asked?.answer
        asked = nil
        answer?.resume(with: result.mapError { $0 })
    }
}

extension AcykaLogin: ASWebAuthenticationPresentationContextProviding {
    func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor {
        #if os(macOS)
        NSApp.keyWindow ?? ASPresentationAnchor()
        #else
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        return scenes.first { $0.activationState == .foregroundActive }?.keyWindow ?? ASPresentationAnchor()
        #endif
    }
}

/// How a sign-in ends when it does not end in tokens.
enum AcykaLoginError: Error {
    /// The person said no, or closed the screen. Nothing to report.
    case cancelled
    /// Something is wrong with the setup or the network. The first is a short name, and
    /// each is explained at https://acyka.dev/en/native/errors; the second is for your log.
    case failed(String, String)
}

/// The person said yes. The code lives for a minute and works once.
struct AcykaCode: Sendable {
    let code: String
    let verifier: String
    let clientID: String
    let redirectURI: String

    func exchange() async throws(AcykaLoginError) -> AcykaTokens {
        var request = URLRequest(url: URL(string: "https://external.moe/oauth2/token")!, timeoutInterval: 15)
        request.httpMethod = "POST"
        request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
        request.httpBody = Data(form([
            ("grant_type", "authorization_code"), ("client_id", clientID), ("code", code),
            ("redirect_uri", redirectURI), ("code_verifier", verifier),
        ]).utf8)
        struct Refusal: Decodable { let error: String; let error_description: String? }
        do {
            let (body, response) = try await URLSession.shared.data(for: request)
            if (response as? HTTPURLResponse)?.statusCode == 200 { return try JSONDecoder().decode(AcykaTokens.self, from: body) }
            let refusal = try? JSONDecoder().decode(Refusal.self, from: body)
            throw AcykaLoginError.failed(refusal?.error ?? "server_error", refusal?.error_description ?? "")
        } catch let error as AcykaLoginError {
            throw error
        } catch {
            throw .failed("server_error", error.localizedDescription)
        }
    }
}

/// `accessToken` goes with every question to the API and lives an hour. `refreshToken`
/// is here only if `offline_access` was asked for, and it changes each time it is used:
/// keep the new one, in the Keychain.
struct AcykaTokens: Decodable, Sendable {
    let accessToken: String
    let expiresIn: Int
    let scope: String?
    let refreshToken: String?
    let idToken: String?

    private enum CodingKeys: String, CodingKey {
        case accessToken = "access_token", expiresIn = "expires_in", scope, refreshToken = "refresh_token", idToken = "id_token"
    }
}

/// One question, and what proves the answer is to it.
private struct Question {
    let clientID: String
    let redirectURI: String
    let scopes: [String]
    let nonce: String?
    let verifier = random(32)
    let state = random(18)

    private var query: String {
        form([
            ("response_type", "code"), ("client_id", clientID), ("redirect_uri", redirectURI),
            ("scope", scopes.joined(separator: " ")), ("state", state),
            ("code_challenge", base64url(Data(SHA256.hash(data: Data(verifier.utf8))))), ("code_challenge_method", "S256"),
        ] + (nonce.map { [("nonce", $0)] } ?? []))
    }

    /// The same for the app and for the browser: whoever is there answers it.
    var address: URL { URL(string: "https://acyka.cc/oauth/app?\(query)")! }
    var inApp: URL { URL(string: "acyka-login://authorize?\(query)")! }

    func read(_ url: URL) -> Result<AcykaCode, AcykaLoginError> {
        let items = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems ?? []
        let said = Dictionary(items.map { ($0.name, $0.value ?? "") }, uniquingKeysWith: { first, _ in first })
        // An answer to somebody else's question, or to one of ours from before. Spending
        // its code would sign this person in as whoever began it.
        guard said["state"] == state else {
            return .failure(.failed("state_mismatch", "The answer is not to the question that was asked."))
        }
        if let code = said["code"], !code.isEmpty {
            return .success(AcykaCode(code: code, verifier: verifier, clientID: clientID, redirectURI: redirectURI))
        }
        if said["error"] == "access_denied" { return .failure(.cancelled) }
        return .failure(.failed(said["error"] ?? "server_error", said["error_description"] ?? "Acyka answered with neither a code nor an error."))
    }
}

private func random(_ bytes: Int) -> String {
    // the system's own generator, which is the cryptographic one on Apple's systems
    base64url(Data((0..<bytes).map { _ in UInt8.random(in: .min ... .max) }))
}

private func base64url(_ data: Data) -> String {
    data.base64EncodedString().replacing("+", with: "-").replacing("/", with: "_").replacing("=", with: "")
}

private func form(_ fields: [(String, String)]) -> String {
    let plain = CharacterSet(charactersIn: "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")
    return fields.map { "\($0)=\($1.addingPercentEncoding(withAllowedCharacters: plain) ?? "")" }.joined(separator: "&")
}
