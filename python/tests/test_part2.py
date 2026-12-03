"""Given the part 2 C exports, verify precision, signatures and callback errors."""

import dataclasses
import inspect
import struct

import pytest
import ricemath_optim_small as optim


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    "name", ["lm_work_len", "lm_robust_work_len", "nelder_mead_work_len", "powell_work_len"]
)
def test_workspace_keywords(name: str, *, single: bool) -> None:
    """Given named dimensions, when called by keyword, then workspace sizes agree."""
    function = getattr(optim, name + ("_f32" if single else ""))
    dimensions = {parameter: 2 for parameter in inspect.signature(function).parameters}
    assert function(**dimensions) == function(*dimensions.values())
