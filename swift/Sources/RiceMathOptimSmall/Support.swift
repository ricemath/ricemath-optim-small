import CRiceMathOptimSmall

/// The kind of an error that the library reports.
public enum ErrorKind: Int32, Sendable {
    case ok = 0
    case invalidInput = 1
    case nonFiniteValue = 2
    case iterationLimit = 3
    case notPositiveDefinite = 4
    case nullPointer = 5
    case panic = 6
    case unknownError = 7
}

/// The error that a call throws when the C library does not answer with status 0.
public struct OptimSmallError: Error, Sendable {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The place of the argument, counted from 0, or nil.
    public let position: Int?
    /// The name of the input that is wrong. It can be empty.
    public let field: String
    /// The reason in words. It can be empty.
    public let reason: String
    /// The expected count, or nil.
    public let expected: UInt64?
    /// The count that was found, or nil.
    public let found: UInt64?
    /// The index of a value, or nil.
    public let index: UInt64?
    /// The expected value, or nil.
    public let expectedValue: Double?
    /// The value that was found, or nil.
    public let foundValue: Double?

    init(status: Int32, detail: rm_optimsmall_error_detail) {
        var copy = detail
        let kindCode = rm_optimsmall_error_kind(status)
        self.kind = ErrorKind(rawValue: kindCode) ?? .unknownError
        let place = Int(status >> 8)
        self.position = place > 0 ? place - 1 : nil
        self.field = withUnsafeBytes(of: &copy.field) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) }
        self.reason = withUnsafeBytes(of: &copy.reason) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) }
        let set = copy.set
        self.expected = set & UInt32(RM_OPTIMSMALL_DETAIL_EXPECTED) != 0 ? copy.expected : nil
        self.found = set & UInt32(RM_OPTIMSMALL_DETAIL_FOUND) != 0 ? copy.found : nil
        self.index = set & UInt32(RM_OPTIMSMALL_DETAIL_INDEX) != 0 ? copy.index : nil
        self.expectedValue = set & UInt32(RM_OPTIMSMALL_DETAIL_EXPECTED_VALUE) != 0 ? copy.expected_value : nil
        self.foundValue = set & UInt32(RM_OPTIMSMALL_DETAIL_FOUND_VALUE) != 0 ? copy.found_value : nil
    }
}

/// Gives the kind of an error status.
public func errorKind(_ code: Int32) -> ErrorKind {
    ErrorKind(rawValue: rm_optimsmall_error_kind(code)) ?? .unknownError
}

/// Gives the name of the kind of an error status.
public func errorKindName(_ code: Int32) -> String {
    String(cString: rm_optimsmall_error_kind_name(code))
}

/// Gives the version text of the C library.
public func version() -> String {
    String(cString: rm_optimsmall_version())
}

func inPtr<T>(_ buffer: UnsafeBufferPointer<T>) -> UnsafePointer<T> {
    buffer.baseAddress ?? UnsafePointer<T>(bitPattern: MemoryLayout<T>.alignment)!
}

func outPtr<T>(_ buffer: UnsafeMutableBufferPointer<T>) -> UnsafeMutablePointer<T> {
    buffer.baseAddress ?? UnsafeMutablePointer<T>(bitPattern: MemoryLayout<T>.alignment)!
}
