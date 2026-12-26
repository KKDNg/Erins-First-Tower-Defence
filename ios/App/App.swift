// The iPhone app: web/ (the first screen and both games) in a window of its own, like EFTD.exe on the PC.
// Everything is inside the app, so it works with no internet. Never draw the games separately here.
import UIKit
import WebKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ app: UIApplication, configurationForConnecting session: UISceneSession, options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let c = UISceneConfiguration(name: nil, sessionRole: session.role)
        c.delegateClass = SceneDelegate.self
        return c
    }
}

final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let scene = scene as? UIWindowScene else { return }
        let w = UIWindow(windowScene: scene)
        w.rootViewController = GameController()
        w.makeKeyAndVisible()
        window = w
        UIApplication.shared.isIdleTimerDisabled = true   // a round can be watched without touching the screen, so the phone mustn't go to sleep
    }
}

/// Hands the pages the files inside the app, at eftd://app/... (a page opened straight from a file can't load the rules or keep saves).
final class Files: NSObject, WKURLSchemeHandler {
    static let root = Bundle.main.resourceURL!.appendingPathComponent("web").standardizedFileURL
    static let types = ["html": "text/html; charset=utf-8", "wasm": "application/wasm", "json": "application/json", "png": "image/png", "jpg": "image/jpeg", "ttf": "font/ttf", "wav": "audio/wav", "txt": "text/plain"]

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        let url = task.request.url!
        let file = Files.root.appendingPathComponent(url.path.hasSuffix("/") || url.path.isEmpty ? url.path + "index.html" : url.path).standardizedFileURL
        let data = file.path.hasPrefix(Files.root.path + "/") ? try? Data(contentsOf: file) : nil
        let head = ["Content-Type": Files.types[file.pathExtension] ?? "application/octet-stream", "Content-Length": String(data?.count ?? 0), "Cache-Control": "no-store"]
        task.didReceive(HTTPURLResponse(url: url, statusCode: data == nil ? 404 : 200, httpVersion: "HTTP/1.1", headerFields: head)!)
        task.didReceive(data ?? Data())
        task.didFinish()
    }
    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}
}

final class GameController: UIViewController, WKNavigationDelegate, WKScriptMessageHandler {
    static let savesKey = "saves"
    var web: WKWebView!

    override var prefersStatusBarHidden: Bool { true }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .landscape }
    // Dragging a cat near an edge mustn't leave the game: the first swipe there only shows the phone's bar, the second one uses it.
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }

    override func viewDidLoad() {
        super.viewDidLoad()
        let green = UIColor(named: "Launch")
        view.backgroundColor = green
        let c = WKWebViewConfiguration()
        c.setURLSchemeHandler(Files(), forURLScheme: "eftd")
        c.mediaTypesRequiringUserActionForPlayback = []
        c.userContentController.add(self, name: "saves")
        c.userContentController.addUserScript(WKUserScript(source: savesScript(), injectionTime: .atDocumentStart, forMainFrameOnly: true))
        c.userContentController.addUserScript(WKUserScript(source: GameController.cameraScript, injectionTime: .atDocumentEnd, forMainFrameOnly: true))
        #if DEBUG
        let start = Testing.prepare(c, self)
        #else
        let start = "index.html"
        #endif
        web = WKWebView(frame: view.bounds, configuration: c)
        web.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        web.isOpaque = false
        web.backgroundColor = green
        web.scrollView.backgroundColor = green
        web.scrollView.isScrollEnabled = false
        web.scrollView.contentInsetAdjustmentBehavior = .never   // the games keep clear of the camera themselves
        web.allowsLinkPreview = false
        web.navigationDelegate = self
        view.addSubview(web)
        web.load(URLRequest(url: URL(string: "eftd://app/" + start)!))
    }

    // iOS says where the camera is only after a page has first been drawn, and tells nobody. So a box as wide as the camera's
    // strips is watched, and when it changes the games lay themselves out again.
    static let cameraScript = """
        (() => {
          const d = document.createElement("div");
          d.style.cssText = "position:fixed;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)";
          document.body.append(d);
          new ResizeObserver(() => dispatchEvent(new Event("resize"))).observe(d, {box: "border-box"});
        })();
        """

    // ---- saves ----
    // The games save in the browser's storage, which iOS may clear when the phone is full. So the app keeps a copy of its own
    // (it's in the phone's backups too) and puts it back if that storage comes up empty. The mark tells an empty storage from
    // one where a save was removed on purpose, as after a finished game.
    func savesScript() -> String {
        let copy = UserDefaults.standard.string(forKey: GameController.savesKey) ?? "{}"
        return """
        (() => {
          const MARK = "eftd-app", copy = \(copy), tell = () => webkit.messageHandlers.saves.postMessage(JSON.stringify({...localStorage}));
          try {
            if (!localStorage.getItem(MARK)) { for (const k in copy) localStorage.setItem(k, copy[k]); localStorage.setItem(MARK, "1"); }
            for (const f of ["setItem", "removeItem", "clear"]) {
              const own = Storage.prototype[f];
              Storage.prototype[f] = function (...a) { const r = own.apply(this, a); if (this === localStorage) tell(); return r; };
            }
            tell();
          } catch (e) {}
        })();
        """
    }
    func userContentController(_ c: WKUserContentController, didReceive message: WKScriptMessage) {
        if message.name == "saves", let text = message.body as? String { UserDefaults.standard.set(text, forKey: GameController.savesKey) }
    }

    // iOS can stop a page that has been out of sight for long: open it again instead of showing nothing.
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) { webView.reload() }
}
