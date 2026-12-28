import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each C function of the header needs a call in the wrapper or a line in the list of reasons.
    func testEveryHeaderFunctionIsCalledOrExplained() throws {
        let header = try readText("capi/include/ricemath_optimsmall.h")
        let names = header.split(separator: "\n").compactMap { line -> String? in
            guard !line.hasPrefix("typedef"), !line.hasPrefix("#"), !line.hasPrefix("/*"), !line.hasPrefix(" *") else { return nil }
            guard let range = line.range(of: "rm_optimsmall_") else { return nil }
            let rest = line[range.lowerBound...]
            guard let paren = rest.firstIndex(of: "(") else { return nil }
            return String(rest[..<paren])
        }
        XCTAssertFalse(names.isEmpty, "the header has no function")
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathOptimSmall")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "the wrapper has no source file")
        var source = ""
        for file in files {
            source += try String(contentsOf: folder.appendingPathComponent(file), encoding: .utf8)
        }
        let list = try readText("swift/not-in-this-package.tsv")
        var explained = Set<String>()
        for line in list.split(separator: "\n") where !line.hasPrefix("#") {
            let parts = line.split(separator: "\t", maxSplits: 1)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a function and a reason: \(line)")
            if let first = parts.first { explained.insert(String(first)) }
        }
        for name in names {
            let called = source.contains(name + "(")
            XCTAssertTrue(called || explained.contains(name), "no Swift call and no reason for \(name)")
        }
        print("coverage: \(names.count) header functions checked, \(explained.count) with a reason")
    }
}
