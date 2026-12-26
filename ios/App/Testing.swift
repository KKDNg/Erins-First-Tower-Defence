// Only in test builds (the simulator), never in the app she gets. See ios/test/run.sh.
#if DEBUG
import UIKit
import WebKit

enum Testing {
    final class Out: NSObject, WKScriptMessageHandler {
        func userContentController(_ c: WKUserContentController, didReceive message: WKScriptMessage) {
            let f = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0].appendingPathComponent("out.txt")
            try? "\(message.body)".write(to: f, atomically: true, encoding: .utf8)
        }
    }
    /// EFTD_PAGE: the page to open. EFTD_JS: a file's worth of script to run on every page; it answers with window.ipc.postMessage(text).
    /// EFTD_WIPE: empty the browser's storage first, as iOS might.
    static func prepare(_ c: WKWebViewConfiguration, _ owner: GameController) -> String {
        let env = ProcessInfo.processInfo.environment
        if env["EFTD_WIPE"] != nil { c.websiteDataStore = .nonPersistent() }
        c.userContentController.add(Out(), name: "out")
        if let js = env["EFTD_JS"] {
            let ipc = "window.ipc = {postMessage: t => webkit.messageHandlers.out.postMessage(t)}; if (!Element.prototype.requestFullscreen) Element.prototype.requestFullscreen = () => Promise.resolve();\n"
            c.userContentController.addUserScript(WKUserScript(source: ipc + js, injectionTime: .atDocumentStart, forMainFrameOnly: true))
        }
        return env["EFTD_PAGE"] ?? "index.html"
    }
}
#endif
