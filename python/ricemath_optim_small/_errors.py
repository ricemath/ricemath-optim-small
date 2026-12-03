"""Errors that carry the status and the detail of a C call."""

from __future__ import annotations

from typing import TYPE_CHECKING

from ._native import LIB

if TYPE_CHECKING:
    from ._native import Detail

_BITS = {"expected": 1, "found": 2, "index": 4, "expected_value": 8, "found_value": 16}


class OptimSmallError(Exception):
    """A C call failed; `status` is the encoded code, `detail` the C detail struct."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the status and the detail fields; unset numbers are None."""
        self.status = status
        self.kind = status & 255
        self.kind_name = (LIB.rm_optimsmall_error_kind_name(self.kind) or b"").decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for field, bit in _BITS.items():
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(OptimSmallError, ValueError):
    """Kind 1: an input is not valid."""


class NonFiniteValueError(OptimSmallError, ArithmeticError):
    """Kind 2: a value is not finite."""


class IterationLimitError(OptimSmallError, ArithmeticError):
    """Kind 3: the iteration or evaluation limit was reached."""


class NotPositiveDefiniteError(OptimSmallError, ArithmeticError):
    """Kind 4: the matrix is not positive definite."""


class NullPointerError(OptimSmallError, ValueError):
    """Kind 5: a required pointer was null."""


class PanicError(OptimSmallError, RuntimeError):
    """Kind 6: the library had an internal error."""


class UnknownError(OptimSmallError, RuntimeError):
    """Kind 7: an error of an unknown kind."""


_CLASSES = {
    1: InvalidInputError,
    2: NonFiniteValueError,
    3: IterationLimitError,
    4: NotPositiveDefiniteError,
    5: NullPointerError,
    6: PanicError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the error class of `code` unless the status is zero."""
    if code:
        raise _CLASSES.get(code & 255, UnknownError)(code, detail)
