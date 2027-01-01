// Prints the text of a patent PDF's pages, read with macOS text recognition (the PDFs are scans).
// Usage: pdf_text <file.pdf>. Patent pages have two columns, so each is read on its own.
import Foundation
import PDFKit
import Vision

func fail(_ message: String) -> Never {
  FileHandle.standardError.write(Data("pdf_text: \(message)\n".utf8))
  exit(1)
}

guard CommandLine.arguments.count == 2 else { fail("expected one file") }
guard let document = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1])) else {
  fail("not a readable PDF")
}
// Claims come last. The longest patents run to hundreds of pages, so only the end is read.
for index in max(0, document.pageCount - 15)..<document.pageCount {
  guard let page = document.page(at: index) else { fail("page \(index + 1) is missing") }
  let box = page.bounds(for: .mediaBox)
  let size = NSSize(width: box.width * 3.5, height: box.height * 3.5)
  let image = page.thumbnail(of: size, for: .mediaBox)
  guard let pixels = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else {
    fail("page \(index + 1) could not be drawn")
  }
  print("=== page \(index + 1) of \(document.pageCount)")
  for left in [0.0, 0.5] {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.regionOfInterest = CGRect(x: left, y: 0, width: 0.5, height: 1)
    do { try VNImageRequestHandler(cgImage: pixels).perform([request]) } catch {
      fail("page \(index + 1): \(error)")
    }
    for line in request.results ?? [] { print(line.topCandidates(1).first?.string ?? "") }
    print("--- column")
  }
}
