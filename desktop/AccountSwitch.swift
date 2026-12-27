// A small AppKit shell around the same local HTML and Rust worker as Windows.
// Only one file from the read-only app bundle is allowed to drive the bridge.
import AppKit
import Foundation
import UniformTypeIdentifiers
import ServiceManagement
import UserNotifications
import WebKit

typealias Object = [String: Any]
enum HostError: Error { case unavailable, invalid }

final class Engine {
    private let task = Process()
    private let input = Pipe()
    private let output = Pipe()
    let queue = DispatchQueue(label: "com.accountswitch.requests", qos: .userInitiated)

    init(empty: Bool) throws {
        guard let exe = Bundle.main.executableURL else { throw HostError.unavailable }
        task.executableURL = exe.deletingLastPathComponent().appendingPathComponent("account-switch-engine")
        task.arguments = [empty ? "--empty-worker" : "--desktop-worker"]
        task.standardInput = input
        task.standardOutput = output
        task.standardError = empty ? FileHandle.standardError : FileHandle.nullDevice
        try task.run()
    }

    private func exactly(_ n: Int) throws -> Data {
        var data = Data()
        while data.count < n {
            guard let block = try output.fileHandleForReading.read(upToCount: n - data.count),
                  !block.isEmpty else { throw HostError.unavailable }
            data.append(block)
        }
        return data
    }

    func request(_ bytes: Data) throws -> Object {
        guard task.isRunning && (2...680000).contains(bytes.count) else { throw HostError.unavailable }
        var length = UInt32(bytes.count).littleEndian
        var frame = Data(bytes: &length, count: 4)
        frame.append(bytes)
        try input.fileHandleForWriting.write(contentsOf: frame)
        let size = Int(try exactly(4).withUnsafeBytes { $0.loadUnaligned(as: UInt32.self) }.littleEndian)
        guard (2...1000000).contains(size),
              let body = try JSONSerialization.jsonObject(with: exactly(size)) as? Object else { throw HostError.invalid }
        return body
    }

    func finish() {
        try? input.fileHandleForWriting.close()
        task.waitUntilExit()
    }
}

final class Application: NSObject, NSApplicationDelegate, WKScriptMessageHandlerWithReply, WKNavigationDelegate, WKUIDelegate {
    let check = CommandLine.arguments.contains("--check-ui") || CommandLine.arguments.contains("--check-demo")
    let demo = CommandLine.arguments.contains("--demo") || CommandLine.arguments.contains("--check-demo")
    var worker: Engine?
    var browser: WKWebView!
    var window: NSWindow!
    var page: URL!
    var selfCheck: String?
    var status: NSStatusItem?
    var ending = false
    var inFlight = 0
    var lastQuota: (String, String, Int, Int)?
    var notificationsEnabled = false
    var alertPreferencesReady = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        do { try start() }
        catch { failure("Could not open the Codex and Antigravity Account Switcher bundle. Download a fresh copy and try again.") }
    }

    func failure(_ message: String) {
        if check { FileHandle.standardError.write(Data((message + "\n").utf8)); exit(1) }
        let alert = NSAlert()
        alert.messageText = "Codex and Antigravity Account Switcher"
        alert.informativeText = message
        alert.runModal()
        NSApp.terminate(nil)
    }

    func trace(_ step: String) {
        if check { FileHandle.standardError.write(Data((step + "\n").utf8)) }
    }

    func matches(_ url: URL?) -> Bool {
        guard let url, url.isFileURL, url.query == nil, url.fragment == nil,
              url.host == page.host || (url.host ?? "").isEmpty && (page.host ?? "").isEmpty
        else { return false }
        return url.standardizedFileURL.resolvingSymlinksInPath().path ==
            page.standardizedFileURL.resolvingSymlinksInPath().path
    }

    func start() throws {
        guard let base = Bundle.main.resourceURL else { throw HostError.unavailable }
        let web = base.appendingPathComponent("dashboard", isDirectory: true)
        page = web.appendingPathComponent(demo ? "demo.html" : "index.html")
        if !demo { worker = try Engine(empty: check) }
        let config = WKWebViewConfiguration()
        config.preferences.javaScriptCanOpenWindowsAutomatically = false
        if check || demo { config.websiteDataStore = .nonPersistent() }
        config.userContentController.addScriptMessageHandler(self, contentWorld: .page, name: "accountSwitch")
        if check {
            selfCheck = try String(contentsOf: web.appendingPathComponent("check.js"), encoding: .utf8)
        }
        let size = NSRect(x: 0, y: 0, width: 1040, height: 750)
        window = NSWindow(contentRect: size, styleMask: [.titled,.closable,.miniaturizable,.resizable],
                          backing: .buffered, defer: false)
        window.title = demo ? "Codex and Antigravity Account Switcher · Demo" : "Codex and Antigravity Account Switcher"
        window.minSize = NSSize(width: 398, height: 470)
        window.isReleasedWhenClosed = false
        browser = WKWebView(frame: size, configuration: config)
        browser.navigationDelegate = self
        browser.uiDelegate = self
        window.contentView = browser
        window.center()
        if check {
            // WKWebView may suspend hidden, never-ordered windows. Exercise an
            // actual rendered document on the runner, with an empty worker.
            window.orderFront(nil)
            trace("Starting the bundled Mac dashboard")
            DispatchQueue.main.asyncAfter(deadline: .now() + 40) { self.failure("The Mac interface self-check timed out.") }
        } else {
            setupMenus()
            show()
        }
        browser.loadFileURL(page, allowingReadAccessTo: web)
    }

    func setupMenus() {
        let menu = NSMenu()
        let top = NSMenuItem()
        menu.addItem(top)
        let app = NSMenu()
        app.addItem(withTitle: "About Codex and Antigravity Account Switcher", action: #selector(NSApplication.orderFrontStandardAboutPanel(_:)), keyEquivalent: "")
        app.addItem(withTitle: "Hide Codex and Antigravity Account Switcher", action: #selector(NSApplication.hide(_:)), keyEquivalent: "h")
        app.addItem(withTitle: "Quit Codex and Antigravity Account Switcher", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        top.submenu = app
        let edit = NSMenu(title: "Edit")
        for (name, action, key) in [("Undo","undo:","z"),("Cut","cut:","x"),("Copy","copy:","c"),("Paste","paste:","v"),("Select All","selectAll:","a")] {
            edit.addItem(withTitle: name, action: NSSelectorFromString(action), keyEquivalent: key)
        }
        let editItem = NSMenuItem(title: "Edit", action: nil, keyEquivalent: "")
        menu.addItem(editItem)
        editItem.submenu = edit
        NSApp.mainMenu = menu
        let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        item.button?.title = "AS"
        item.button?.toolTip = "Codex and Antigravity Account Switcher"
        status = item
        updateMenu("system", locked: false, canLock: false)
    }

    func updateMenu(_ language: String, locked: Bool, canLock: Bool) {
        let lang = (language == "system" ? Locale.preferredLanguages.first ?? "en" : language).prefix(2)
        let labels = ["es":["Abrir","Actualizar uso","Bloquear","Salir"],"hi":["खोलें","उपयोग जाँचें","लॉक करें","बाहर निकलें"],
                      "zh":["打开","刷新用量","锁定","退出"],"it":["Apri","Aggiorna utilizzo","Blocca","Esci"]][String(lang)] ??
                     ["Open","Refresh usage","Lock profiles","Quit"]
        let choices = NSMenu()
        choices.addItem(withTitle: labels[0]+" Codex and Antigravity Account Switcher", action: #selector(show), keyEquivalent: "").target = self
        if !demo && !locked {
            choices.addItem(withTitle: labels[1], action: #selector(refresh), keyEquivalent: "").target = self
            if canLock { choices.addItem(withTitle: labels[2], action: #selector(lock), keyEquivalent: "").target = self }
        }
        choices.addItem(.separator())
        choices.addItem(withTitle: labels[3], action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        status?.menu = choices
    }

    @objc func show() {
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }
    @objc func refresh() { menuCommand(["op":"refresh","automatic":false]) }
    @objc func lock() { menuCommand(["op":"security","action":"lock","confirmed":true]) }
    func menuCommand(_ request: Object) {
        if inFlight != 0 { show(); return }
        submit(request) { _ in
            self.browser.evaluateJavaScript("window.dispatchEvent(new Event('account-switch-refresh'))")
        }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool { show(); return true }
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        if ending { return .terminateLater }
        ending = true
        guard let worker else { return .terminateNow }
        worker.queue.async {
            worker.finish()
            DispatchQueue.main.async { NSApp.reply(toApplicationShouldTerminate: true) }
        }
        return .terminateLater
    }

    func observe(_ state: Object) {
        guard !check, let settings = state["settings"] as? Object else { return }
        let locked = state["locked"] as? Bool == true
        updateMenu(settings["language"] as? String ?? "system", locked: locked,
                   canLock: (state["security"] as? Object)?["pin"] as? Bool == true)
        let profiles = (state["accounts"] as? [Object] ?? []).filter { $0["active"] as? Bool == true && !($0["error"] is String) }
        let item = profiles.first(where: { $0["provider"] as? String == "codex" && $0["usage"] is Object }) ?? profiles.first
        let usage = item?["usage"] as? Object
        let period = [settings["window"] as? String ?? "five","weekly","five","thirty"].first { usage?[$0] is NSNumber }
        let threshold = settings["low"] as? Int ?? 0
        let enabled = !locked && threshold > 0 && settings["monitor"] as? Bool == true
        if !alertPreferencesReady || enabled != notificationsEnabled {
            if enabled && alertPreferencesReady {
                UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { _,_ in }
            }
            alertPreferencesReady = true
            notificationsEnabled = enabled
        }
        guard !locked, let id = item?["id"] as? String, let metric = period, let n = (usage?[metric] as? NSNumber)?.intValue else {
            status?.button?.title = "AS"
            status?.button?.toolTip = "Codex and Antigravity Account Switcher"
            lastQuota = nil
            return
        }
        let windowName = metric == "five" ? "5h" : (metric == "weekly" ? "7d" : "30d")
        status?.button?.title = settings["badge"] as? Bool == true ? "\(n)%" : "AS"
        status?.button?.toolTip = "Codex and Antigravity Account Switcher · \(windowName) · \(n)%"
        if enabled, let prev = lastQuota, prev.0 == id, prev.1 == metric, prev.2 == threshold, prev.3 > threshold && n <= threshold {
            let content = UNMutableNotificationContent()
            content.title = "Codex and Antigravity Account Switcher"
            content.body = "\(windowName) · \(n)%"
            UNUserNotificationCenter.current().add(UNNotificationRequest(identifier:"accountswitch.low",content:content,trigger:nil))
        }
        lastQuota = (id,metric,threshold,n)
    }

    func submit(_ request: Object, completion: @escaping (Object) -> Void) {
        let denied: Object = ["ok":false,"error":"Unable to complete this request. Check the desktop app."]
        guard !ending, !demo, let worker, inFlight < 96,
              let body = try? JSONSerialization.data(withJSONObject: request),
              (2...680000).contains(body.count) else { completion(denied); return }
        inFlight += 1
        worker.queue.async {
            let response = (try? worker.request(body)) ?? denied
            DispatchQueue.main.async {
                self.inFlight -= 1
                self.trace(response["ok"] as? Bool == true ? "Empty worker replied" : "Request failed")
                var result = response
                if response["ok"] as? Bool == true, var state = response["state"] as? Object, state["settings"] != nil {
                    if !self.check {
                        let service = SMAppService.mainApp
                        if request["op"] as? String == "startup", request["confirmed"] as? Bool == true,
                           let want = request["enabled"] as? Bool {
                            do {
                                if want { try service.register() } else { try service.unregister() }
                                if want && service.status != .enabled { throw HostError.unavailable }
                            } catch {
                                completion(["ok":false,"error":"Check Login Items in System Settings for Codex and Antigravity Account Switcher."])
                                return
                            }
                        }
                        state["startup"] = service.status == .enabled
                    }
                    result["state"] = state
                    self.observe(state)
                }
                completion(result)
            }
        }
    }

    func userContentController(_ userContentController: WKUserContentController,
        didReceive message: WKScriptMessage, replyHandler: @escaping (Any?, String?) -> Void) {
        guard message.frameInfo.isMainFrame, message.webView === browser, matches(browser.url),
              let body = message.body as? Object else {
            replyHandler(nil,"Invalid source")
            if check { failure("Rejected the local Mac self-check origin.") }
            return
        }
        trace("Received a local WebKit message")
        if check, let ok = body["test"] as? Bool {
            replyHandler(true,nil)
            print(ok ? "Codex and Antigravity Account Switcher Mac self-check passed" : "Codex and Antigravity Account Switcher Mac self-check failed")
            exit(ok ? 0 : 1)
        }
        if demo && body["closeDemo"] as? Bool == true { replyHandler(true,nil); NSApp.terminate(nil); return }
        guard let request = body["request"] as? Object, body["seq"] is NSNumber else { replyHandler(nil,"Invalid request");return }
        submit(request) { result in replyHandler(result,nil) }
    }

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        let ok = action.targetFrame?.isMainFrame == true && matches(action.request.url)
            && (action.request.httpMethod ?? "GET") == "GET"
        decisionHandler(ok ? .allow : .cancel)
        if check && !ok { failure("Blocked a navigation during the Mac self-check.") }
    }
    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard check, let script = selfCheck else { return }
        guard matches(webView.url) else { failure("Wrong dashboard file."); return }
        selfCheck = nil
        trace("Dashboard loaded. Checking the rendered page")
        webView.evaluateJavaScript(script + "\n;true") { _, error in
            if error != nil { self.failure("Could not start the dashboard check.") }
            self.trace("Started the WebKit check script")
        }
    }
    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failure("Unable to load the Codex and Antigravity Account Switcher dashboard.")
    }
    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        failure("Could not open the bundled interface.")
    }
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        failure("The Mac interface stopped. Reopen Codex and Antigravity Account Switcher.")
    }
    func webView(_ webView: WKWebView, runOpenPanelWith parameters: WKOpenPanelParameters, initiatedByFrame frame: WKFrameInfo, completionHandler: @escaping ([URL]?) -> Void) {
        guard !check, frame.isMainFrame, matches(webView.url) else {completionHandler(nil);return}
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.image]
        panel.canChooseDirectories = false
        panel.allowsMultipleSelection = false
        panel.beginSheetModal(for: window) { answer in completionHandler(answer == .OK ? panel.urls : nil) }
    }
}

signal(SIGPIPE, SIG_IGN)
let application = NSApplication.shared
let delegate = Application()
application.delegate = delegate
if !delegate.check {
    let others = NSRunningApplication.runningApplications(withBundleIdentifier: Bundle.main.bundleIdentifier ?? "")
    if !delegate.demo, let existing = others.first(where: { $0.processIdentifier != getpid() }) {
        existing.activate(options: [.activateAllWindows])
        exit(0)
    }
}
application.setActivationPolicy(delegate.check ? .accessory : .regular)
application.run()
