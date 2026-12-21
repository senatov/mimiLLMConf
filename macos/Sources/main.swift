import AppKit
import UniformTypeIdentifiers

private func report(level: EditorLevel, message: String, function: String = #function, line: UInt32 = #line) {
    editorLog(level: level, message: "Editor.\(function):\(line) - \(message)")
}

@MainActor
final class Editor: NSObject, NSApplicationDelegate, NSTextFieldDelegate {
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 640, height: 360),
                          styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
    let models = NSPopUpButton()
    let context = NSTextField(string: "8192")
    let output = NSTextField(wrappingLabelWithString: "")
    struct Profile: Codable {
        let model: String
        let context: String

        func xml() throws -> Data {
            let encoder = PropertyListEncoder()
            encoder.outputFormat = .xml
            return try encoder.encode(self)
        }
    }

    let profileURL = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent(".mimi/mimiLLMConf/profile.plist")

    func store(_ value: Profile) throws {
        try FileManager.default.createDirectory(at: profileURL.deletingLastPathComponent(),
                                                withIntermediateDirectories: true)
        try value.xml().write(to: profileURL, options: .atomic)
        report(level: .info, message: "Profile saved")
    }

    func restore() {
        do {
            let saved: Profile
            if FileManager.default.fileExists(atPath: profileURL.path) {
                saved = try PropertyListDecoder().decode(Profile.self, from: Data(contentsOf: profileURL))
            } else {
                let defaults = UserDefaults.standard
                guard let path = defaults.string(forKey: "model") else { return }
                saved = Profile(model: path, context: defaults.string(forKey: "context") ?? "8192")
                try store(saved)
            }
            add(URL(fileURLWithPath: saved.model))
            context.stringValue = saved.context
            report(level: .info, message: "Profile restored")
        } catch {
            report(level: .error, message: "Cannot restore profile (code \((error as NSError).code))")
        }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        let menu = NSMenu()
        let application = NSMenu()
        menu.addItem(withTitle: "", action: nil, keyEquivalent: "").submenu = application
        application.addItem(withTitle: "Quit mimiLLMConf", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        let edit = NSMenu(title: "Edit")
        menu.addItem(withTitle: "", action: nil, keyEquivalent: "").submenu = edit
        for (name, key) in [("Cut", "x"), ("Copy", "c"), ("Paste", "v"), ("Select All", "a")] {
            let action = name == "Select All" ? "selectAll" : name.lowercased()
            edit.addItem(withTitle: name, action: NSSelectorFromString(action + ":"), keyEquivalent: key)
        }
        NSApp.mainMenu = menu
        window.title = "mimiLLMConf"
        let title = NSTextField(labelWithString: "Local model profile")
        title.font = .systemFont(ofSize: 22, weight: .semibold)
        let browse = NSButton(title: "Choose GGUF…", target: self, action: #selector(choose))
        let save = NSButton(title: "Save profile", target: self, action: #selector(saveProfile))
        save.keyEquivalent = "\r"
        let row = NSStackView(views: [models, browse])
        let size = NSStackView(views: [NSTextField(labelWithString: "Context (tokens)"), context])
        let stack = NSStackView(views: [title, row, size, NSTextField(labelWithString: "llama-server preview"), output, save])
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 14
        stack.frame = window.contentView!.bounds.insetBy(dx: 28, dy: 20)
        window.contentView!.addSubview(stack)
        output.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        output.isSelectable = true
        output.preferredMaxLayoutWidth = 580
        models.widthAnchor.constraint(equalToConstant: 440).isActive = true
        context.widthAnchor.constraint(equalToConstant: 110).isActive = true
        let folder = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent(".local/share/local-qwen/models")
        do {
            let files = try FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)
            for url in files.sorted(by: { $0.path < $1.path }) where url.pathExtension.lowercased() == "gguf" {
                add(url)
            }
            report(level: .debug, message: "Discovered \(models.numberOfItems) models")
        } catch {
            report(level: .warning, message: "Model scan failed (code \((error as NSError).code))")
        }
        restore()
        models.target = self
        models.action = #selector(refresh)
        context.delegate = self
        context.target = self
        context.action = #selector(refresh)
        refresh()
        window.center()
        window.makeKeyAndOrderFront(nil)
        NSApp.activate()
    }

    func add(_ url: URL) {
        if let item = models.itemArray.first(where: { $0.representedObject as? String == url.path }) {
            models.select(item)
            return
        }
        let item = NSMenuItem(title: url.lastPathComponent, action: nil, keyEquivalent: "")
        item.representedObject = url.path
        models.menu?.addItem(item)
        models.select(item)
    }

    @objc func choose() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [UTType(filenameExtension: "gguf") ?? .data]
        if panel.runModal() == .OK, let url = panel.url { add(url); refresh() }
    }

    var model: String { models.selectedItem?.representedObject as? String ?? "" }
    var profile: Preview { preview(model: model, context: UInt32(context.stringValue) ?? 0) }

    func controlTextDidChange(_ notification: Notification) { refresh() }

    @objc func refresh() {
        let result = profile
        output.stringValue = result.error.isEmpty ? result.arguments.joined(separator: " ") : result.error
    }

    @objc func saveProfile() {
        let result = profile
        guard result.error.isEmpty else {
            output.stringValue = result.error
            report(level: .warning, message: result.error)
            return
        }
        do {
            try store(Profile(model: model, context: context.stringValue))
            output.stringValue = result.arguments.joined(separator: " ") + "\nSaved locally"
        } catch {
            report(level: .error, message: "Profile save failed (code \((error as NSError).code))")
            output.stringValue = error.localizedDescription
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        report(level: .info, message: "Editor closing")
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

if CommandLine.arguments.contains("--self-test") {
    let result = preview(model: "", context: 8192)
    guard !result.error.isEmpty else { exit(1) }
    let sample = Editor.Profile(model: "A & B.gguf", context: "8192")
    let data = try sample.xml()
    let decoded = try PropertyListDecoder().decode(Editor.Profile.self, from: data)
    guard data.starts(with: "<?xml".utf8), decoded.model == sample.model,
          decoded.context == sample.context else { exit(1) }
    print("Swift → UniFFI → Rust and XML profile OK")
    exit(0)
}
report(level: .info, message: "Editor starting")
let app = NSApplication.shared
let editor = Editor()
app.delegate = editor
app.setActivationPolicy(.regular)
app.run()
