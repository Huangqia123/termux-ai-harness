import SwiftUI
import WebKit

/// 2.1.0 iOS/iPadOS 外壳：先承载内置网页界面，后续接入 llama.cpp xcframework 做进程内推理。
struct WebShellView: UIViewRepresentable {
    func makeCoordinator() -> Coordinator { Coordinator() }

    func makeUIView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        config.allowsInlineMediaPlayback = true

        let view = WKWebView(frame: .zero, configuration: config)
        view.isOpaque = false
        view.backgroundColor = UIColor(red: 7.0 / 255.0, green: 8.0 / 255.0, blue: 12.0 / 255.0, alpha: 1.0)
        view.scrollView.backgroundColor = view.backgroundColor
        view.navigationDelegate = context.coordinator

        if let www = Bundle.main.url(forResource: "www", withExtension: nil) {
            let index = www.appendingPathComponent("index.html")
            view.loadFileURL(index, allowingReadAccessTo: www)
        } else {
            view.loadHTMLString(
                "<html><body style='background:#07080c;color:#e6e9ef;font-family:-apple-system'>www resources missing</body></html>",
                baseURL: nil
            )
        }
        return view
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {}

    final class Coordinator: NSObject, WKNavigationDelegate {}
}