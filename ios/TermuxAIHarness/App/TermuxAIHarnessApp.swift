import SwiftUI

@main
struct TermuxAIHarnessApp: App {
    var body: some Scene {
        WindowGroup {
            WebShellView()
                .preferredColorScheme(.dark)
        }
    }
}