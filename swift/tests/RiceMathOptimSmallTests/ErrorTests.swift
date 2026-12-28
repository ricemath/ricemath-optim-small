import RiceMathOptimSmall
import XCTest

final class ErrorTests: XCTestCase {
    func testNotPositiveDefinite() {
        var matrix = [1.0, 2.0, 2.0, 1.0]
        XCTAssertThrowsError(try choleskyFactor(&matrix, 2)) { error in
            XCTAssertEqual((error as? OptimSmallError)?.kind, .notPositiveDefinite)
        }
    }

    func testInvalidInputNamesTheField() throws {
        let options = try optionsDefault()
        XCTAssertThrowsError(try golden({ $0 * $0 }, Double.nan, 1.0, options)) { error in
            guard let found = error as? OptimSmallError else { return XCTFail("wrong error type") }
            XCTAssertEqual(found.kind, .invalidInput)
            XCTAssertFalse(found.field.isEmpty)
            XCTAssertNotNil(found.position)
        }
    }

    func testNonFiniteStart() throws {
        let options = try optionsDefault()
        XCTAssertThrowsError(try golden({ _ in Double.nan }, 0.0, 1.0, options)) { error in
            XCTAssertEqual((error as? OptimSmallError)?.kind, .nonFiniteValue)
        }
    }

    func testNames() {
        XCTAssertEqual(errorKind(4), .notPositiveDefinite)
        XCTAssertFalse(errorKindName(1).isEmpty)
        XCTAssertFalse(version().isEmpty)
    }
}
