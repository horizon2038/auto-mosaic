import PhotosUI
import SwiftUI
import UniformTypeIdentifiers

@main
struct AutoMosaic: App {
    var body: some Scene {
        WindowGroup { Editor().preferredColorScheme(.dark) }
    }
}

private struct PNG: FileDocument {
    static var readableContentTypes: [UTType] { [.png] }
    let bytes: Data
    init(_ data: Data) { bytes = data }
    init(configuration: ReadConfiguration) throws {
        guard let data = configuration.file.regularFileContents else { throw CocoaError(.fileReadCorruptFile) }
        bytes = data
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: bytes)
    }
}

private enum Operation {
    case open(PhotosPickerItem)
    case mask(CGPoint, CGPoint)
    case undo, redo, save

    func run() async throws -> (Data, Int32) {
        mosaic_init()
        let buffer: MosaicBuffer
        switch self {
        case .open(let item):
            guard let data = try await item.loadTransferable(type: Data.self) else {
                throw CocoaError(.fileReadCorruptFile)
            }
            buffer = data.withUnsafeBytes { mosaic_open($0.bindMemory(to: UInt8.self).baseAddress, $0.count) }
        case let .mask(a, b):
            buffer = mosaic_edit(0, Float(a.x), Float(a.y), Float(b.x), Float(b.y))
        case .undo:
            buffer = mosaic_edit(1, 0, 0, 0, 0)
        case .redo:
            buffer = mosaic_edit(2, 0, 0, 0, 0)
        case .save:
            buffer = mosaic_export()
        }
        defer { mosaic_free(buffer) }
        guard buffer.len > 0, let data = buffer.data else { throw CocoaError(.fileReadCorruptFile) }
        return (Data(bytes: data, count: buffer.len), mosaic_status())
    }
}

private struct Editor: View {
    @State private var selection: PhotosPickerItem?
    @State private var image: UIImage?
    @State private var rectangle: CGRect?
    @State private var busy = false
    @State private var flags: Int32 = 0
    @State private var output: PNG?
    @State private var saving = false
    @State private var message = "写真を選択してください"

    private func perform(_ operation: Operation) {
        guard !busy else { return }
        busy = true
        Task {
            defer { busy = false }
            do {
                let (data, status) = try await Task.detached(priority: .userInitiated) {
                    try await operation.run()
                }.value
                flags = status
                if case .save = operation {
                    output = PNG(data)
                    saving = true
                } else {
                    image = UIImage(data: data)
                    message = status & 8 != 0 ? "顔検出に失敗しました。手動で追加できます" : "隠したい範囲をドラッグで追加できます"
                }
            } catch {
                message = "画像を処理できませんでした"
            }
        }
    }

    private func canvas(_ image: UIImage) -> some View {
        Image(uiImage: image).resizable().scaledToFit()
            .overlay {
                GeometryReader { view in
                    let size = view.size
                    Color.clear.contentShape(Rectangle())
                        .overlay(alignment: .topLeading) {
                            if let rect = rectangle {
                                Rectangle().stroke(.mint, lineWidth: 2)
                                    .frame(width: rect.width, height: rect.height)
                                    .offset(x: rect.minX, y: rect.minY)
                            }
                        }
                        .gesture(DragGesture(minimumDistance: 3)
                            .onChanged { drag in
                                rectangle = CGRect(origin: drag.startLocation, size: drag.translation).standardized
                            }
                            .onEnded { drag in
                                rectangle = nil
                                guard abs(drag.translation.width) > 2, abs(drag.translation.height) > 2 else { return }
                                let unit = { (p: CGPoint) in CGPoint(x: p.x / size.width, y: p.y / size.height) }
                                perform(.mask(unit(drag.startLocation), unit(drag.location)))
                            })
                }
            }
    }

    var body: some View {
        VStack(spacing: 18) {
            HStack {
                PhotosPicker("写真を開く", selection: $selection, matching: .images, preferredItemEncoding: .compatible)
                    .onChange(of: selection) { item in
                        if let item { perform(.open(item)); selection = nil }
                    }
                Spacer()
                Button { perform(.undo) } label: { Image(systemName: "arrow.uturn.backward") }
                    .disabled(flags & 2 == 0)
                Button { perform(.redo) } label: { Image(systemName: "arrow.uturn.forward") }
                    .disabled(flags & 4 == 0)
                Button("保存") { perform(.save) }.disabled(flags & 1 == 0)
            }.buttonStyle(.bordered)
            Spacer(minLength: 0)
            if let image { canvas(image) }
            Spacer(minLength: 0)
            if busy { ProgressView() } else { Text(message).font(.footnote) }
        }
        .tint(.mint).padding().disabled(busy)
        .fileExporter(isPresented: $saving, document: output, contentType: .png, defaultFilename: "mosaic") { result in
            output = nil
            if case .failure = result { message = "保存できませんでした" }
        }
    }
}
