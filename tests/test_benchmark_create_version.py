from __future__ import annotations

import pytest
from packaging.version import Version as PackagingVersion

from packaging_core import Version as CoreVersion

BENCHMARK_CASES = [
    "1.2.3",
    "1!1.2.3rc4.post5.dev6+abc.1",
    "2026.3.10.1",
]


@pytest.mark.parametrize("version", BENCHMARK_CASES)
def test_benchmark_create_core(benchmark, version: str) -> None:
    benchmark(CoreVersion, version)


@pytest.mark.parametrize("version", BENCHMARK_CASES)
def test_benchmark_create_packaging(benchmark, version: str) -> None:
    benchmark(PackagingVersion, version)
