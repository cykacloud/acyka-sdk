import SwiftUI

@main
struct ExampleApp: App {
    // from Example.xcconfig, so that the example has nobody's in it
    // show
    @State private var login = AcykaLogin(
        clientID: Bundle.main.object(forInfoDictionaryKey: "AcykaClientID") as! String,
        host: Bundle.main.object(forInfoDictionaryKey: "AcykaLoginHost") as! String
    )
    // end
    @State private var status = ""

    var body: some Scene {
        WindowGroup {
            VStack(spacing: 24) {
                Text(status).font(.title2).multilineTextAlignment(.center)
                Button("Sign in with Acyka") { Task { await signIn() } }.buttonStyle(.borderedProminent)
            }
            .padding(40)
            .frame(minWidth: 320, minHeight: 240)
            // show
            // the answer comes back as a link
            .onOpenURL { login.handle($0) }
            // end
        }
    }

    // show
    private func signIn() async {
        do {
            let tokens = try await login.signIn(scopes: ["openid", "profile", "lists:read"])
            status = "Hello, \(try await name(tokens))"
        } catch AcykaLoginError.cancelled {
            status = "Not signed in"
        } catch AcykaLoginError.failed(let error, let description) {
            print(error, description)
            status = error
        } catch {
            status = error.localizedDescription
        }
    }
    // end

    /// Who signed in. An app that keeps the tokens keeps them in the Keychain.
    private func name(_ tokens: AcykaTokens) async throws -> String {
        struct Person: Decodable { let preferred_username: String }
        var request = URLRequest(url: URL(string: "https://external.moe/oauth2/userinfo")!)
        request.setValue("Bearer \(tokens.accessToken)", forHTTPHeaderField: "Authorization")
        let (body, _) = try await URLSession.shared.data(for: request)
        return try JSONDecoder().decode(Person.self, from: body).preferred_username
    }
}
