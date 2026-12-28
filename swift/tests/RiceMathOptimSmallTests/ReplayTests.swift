import Foundation
import RiceMathOptimSmall
import XCTest

final class ReplayTests: XCTestCase {
    private static let epsilon = Double.ulpOfOne

    private func problem(_ name: String, _ x: Double) -> Double {
        switch name {
        case "parabola": return (x - 2) * (x - 2)
        case "cosine": return cos(x)
        case "exp_lin": return exp(x) - 2 * x
        case "recip": return x + 1 / x
        case "offset": return 1000 + (x - 0.3) * (x - 0.3)
        case "far": return (x - 1000.25) * (x - 1000.25)
        case "edge": return x
        default: return Double.nan
        }
    }

    private func number(_ text: Substring) -> Double {
        text == "-" ? Double.nan : (Double(text) ?? Double.nan)
    }

    /// Replay the scalar rows of the data file that the Java tests replay, with the same bounds.
    func testReplayScalarRows() throws {
        let text = try readText("tests/fixtures/cases.tsv")
        var rows = 0
        var replayed = Set<String>()
        for line in text.split(separator: "\n") where !line.hasPrefix("#") && !line.hasPrefix("function\t") {
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            guard c.count >= 17, c[0] == "golden" || c[0] == "brent_min", c[11] == "-" else { continue }
            let name = String(c[1])
            if problem(name, 0.5).isNaN { continue }
            let base = try optionsDefault()
            let xtol = number(c[6]), ftol = number(c[7]), evals = number(c[8])
            let options = Options(
                xtolAbs: xtol.isNaN ? base.xtolAbs : xtol, xtolRel: xtol.isNaN ? base.xtolRel : xtol,
                ftolAbs: ftol.isNaN ? base.ftolAbs : ftol, ftolRel: ftol.isNaN ? base.ftolRel : ftol,
                gtol: base.gtol, maxIter: base.maxIter, maxEvals: evals.isNaN ? base.maxEvals : UInt32(evals))
            let f: (Double) -> Double = { [self] x in problem(name, x) }
            let result = c[0] == "golden"
                ? try golden(f, number(c[3]), number(c[4]), options)
                : try brentMin(f, number(c[3]), number(c[4]), options)
            let got = Int(c[10]) == 0 ? result.x : result.value
            let want = number(c[12])
            let bound = number(c[15]) * number(c[16]) * (c[14] == "abs" ? 1.0 : Self.epsilon)
            XCTAssertLessThanOrEqual(abs(got - want), bound, "\(line) got \(got) want \(want) bound \(bound)")
            rows += 1
            replayed.insert(String(c[0]))
        }
        XCTAssertGreaterThan(rows, 20, "too few rows replayed")
        print("replay: \(rows) rows of \(replayed.sorted().joined(separator: ", ")) in double")
        print("no replay data in this package: the other functions have rows in the data file that only the Rust tests use; they are checked by the property tests of this package")
    }

    /// The float form finds the same minimum of the parabola as the double form, at float accuracy.
    func testFloatForm() throws {
        let options = try optionsDefault()
        let single = try golden({ (x: Float) in (x - 2) * (x - 2) }, 0.0, 5.0, try optionsDefaultF32())
        let double = try golden({ (x: Double) in (x - 2) * (x - 2) }, 0.0, 5.0, options)
        XCTAssertEqual(Double(single.x), double.x, accuracy: 1e-3)
        XCTAssertEqual(Double(single.value), double.value, accuracy: 1e-5)
    }

    /// Property checks of the matrix functions: the factor of [4 2; 2 3] has 2 in its first entry.
    func testCholesky() throws {
        var a = [4.0, 2.0, 2.0, 3.0]
        try choleskyFactor(&a, 2)
        XCTAssertEqual(a[0], 2, accuracy: 1e-12)
        XCTAssertEqual(a[2], 1, accuracy: 1e-12)
        var b = [8.0, 7.0]
        try choleskySolve(a, 2, &b)
        XCTAssertEqual(4 * b[0] + 2 * b[1], 8, accuracy: 1e-9)
        XCTAssertEqual(2 * b[0] + 3 * b[1], 7, accuracy: 1e-9)
    }

    /// The functions that need a work array make it themselves.
    func testWorkArrays() throws {
        let options = try optionsDefault()
        var x = [3.0, -1.0]
        let rosen: (UnsafeBufferPointer<Double>) -> Double = { p in (p[0] - 1) * (p[0] - 1) + (p[1] - 2) * (p[1] - 2) }
        let result = try nelderMead(rosen, &x, options)
        XCTAssertEqual(x[0], 1, accuracy: 1e-3)
        XCTAssertEqual(x[1], 2, accuracy: 1e-3)
        XCTAssertLessThan(result.value, 1e-6)
        var y = [3.0, -1.0]
        _ = try powell(rosen, &y, options)
        XCTAssertEqual(y[1], 2, accuracy: 1e-3)
        var z = [0.0, 0.0]
        _ = try nelderMeadBounded(rosen, &z, [-5.0, -5.0], [5.0, 5.0], options)
        XCTAssertEqual(z[0], 1, accuracy: 1e-3)
        var w = [0.0]
        let residual: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void = { p, out in
            out[0] = p[0] - 3
            out[1] = 2 * p[0] - 6
        }
        _ = try levenbergMarquardtFd(residual, &w, 2, options)
        XCTAssertEqual(w[0], 3, accuracy: 1e-6)
    }
}
