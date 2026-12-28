import Dispatch
import Foundation
import RiceMathOptimSmall
import XCTest

private final class Tally: @unchecked Sendable {
    private let lock = NSLock()
    private var bad = 0
    func add() { lock.lock(); bad += 1; lock.unlock() }
    var count: Int { lock.lock(); defer { lock.unlock() }; return bad }
}

final class ThreadTests: XCTestCase {
    /// Four threads call the library at the same time; each result equals the result of one thread.
    func testFourThreads() throws {
        let options = try optionsDefault()
        let want = try golden({ x in (x - 2) * (x - 2) }, 0.0, 5.0, options).x
        let tally = Tally()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<200 {
                guard let got = try? golden({ x in (x - 2) * (x - 2) }, 0.0, 5.0, options), got.x == want else {
                    tally.add()
                    continue
                }
            }
        }
        XCTAssertEqual(tally.count, 0, "calls differ")
    }
}
