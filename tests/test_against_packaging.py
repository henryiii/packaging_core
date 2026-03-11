from __future__ import annotations

import pytest
from packaging.version import InvalidVersion, Version as PackagingVersion

from packaging_core import Version as CoreVersion


VALID_VERSIONS = [
    "1",
    "1.0",
    "1.2.3",
    "0!1.0",
    "1!2.0.0",
    "1.0a1",
    "1.0a",
    "1.0b2",
    "1.0rc3",
    "1.0.post1",
    "1.0-1",
    "1.0.dev4",
    "1.0a1.post2.dev3",
    "v1.2.3",
    "1.2.3+abc",
    "1.2.3+ABC.def-1",
]

INVALID_VERSIONS = [
    "",
    "foo",
    "1..0",
    "1.0+",
    "1.0+..abc",
    "1.0!",
]

# This list must be in the correct sorting order
SORTED_VERSIONS = [
    # Implicit epoch of 0
    "1.0.dev0",
    "1.0.dev456",
    "1.0.dev456+local",
    "1.0a0",
    "1.0a0.post0.dev0",
    "1.0a0.post0",
    "1.0a1.dev1",
    "1.0a1.dev1+local",
    "1.0a1",
    "1.0a1+local",
    "1.0b0",
    "1.0b1.dev456",
    "1.0b2",
    "1.0b2.post345.dev456",
    "1.0b2.post345",
    "1.0b2-346",
    "1.0rc0",
    "1.0rc1.dev1",
    "1.0c1",
    "1.0rc2",
    "1.0",
    "1.0.post0.dev0",
    "1.0.post0",
    "1.0.post456.dev34",
    "1.0.post456",
    "1.0.post456+local",
    "1.0.1.dev1",
    "1.0.1a1",
    "1.0.1",
    "1.0.1+local",
    "1.0.1.post1",
    "1.1.dev1",
    "1.2+a",
    "1.2+abc",
    "1.2+abcdef",
    "1.2+def",
    "1.2+0",
    "1.2+1",
    "1.2+1.abc",
    "1.2+1.1",
    "1.2+1.1.0",
    "1.2+2",
    "1.2+123",
    "1.2+123456",
    "1.2.r32+123456",
    "1.2.rev33+123456",
    # Explicit epoch of 1
    "1!1.0.dev0",
    "1!1.0.dev456",
    "1!1.0.dev456+local",
    "1!1.0a0",
    "1!1.0a0.post0.dev0",
    "1!1.0a0.post0",
    "1!1.0a1.dev1",
    "1!1.0a1.dev1+local",
    "1!1.0a1",
    "1!1.0a1+local",
    "1!1.0b0",
    "1!1.0b1.dev456",
    "1!1.0b2",
    "1!1.0b2.post345.dev456",
    "1!1.0b2.post345",
    "1!1.0b2-346",
    "1!1.0rc0",
    "1!1.0rc1.dev1",
    "1!1.0c1",
    "1!1.0rc2",
    "1!1.0",
    "1!1.0.post0.dev0",
    "1!1.0.post0",
    "1!1.0.post456.dev34",
    "1!1.0.post456",
    "1!1.0.post456+local",
    "1!1.0.1.dev1",
    "1!1.0.1a1",
    "1!1.0.1",
    "1!1.0.1+local",
    "1!1.0.1.post1",
    "1!1.1.dev1",
    "1!1.2+a",
    "1!1.2+abc",
    "1!1.2+abcdef",
    "1!1.2+def",
    "1!1.2+0",
    "1!1.2+1",
    "1!1.2+1.abc",
    "1!1.2+1.1",
    "1!1.2+1.1.0",
    "1!1.2+2",
    "1!1.2+123",
    "1!1.2+123456",
    "1!1.2.r32+123456",
    "1!1.2.rev33+123456",
]



def assert_equivalent(version: str) -> None:
    left = CoreVersion(version)
    right = PackagingVersion(version)

    assert str(left) == str(right)
    assert repr(left) == repr(right)

    assert left.epoch == right.epoch
    assert left.release == right.release
    assert left.pre == right.pre
    assert left.post == right.post
    assert left.dev == right.dev
    assert left.local == right.local

    assert left.public == right.public
    assert left.base_version == right.base_version

    assert left.is_prerelease == right.is_prerelease
    assert left.is_postrelease == right.is_postrelease
    assert left.is_devrelease == right.is_devrelease

    assert left.major == right.major
    assert left.minor == right.minor
    assert left.micro == right.micro


@pytest.mark.parametrize("version", VALID_VERSIONS)
def test_valid_versions_match_packaging(version: str) -> None:
    assert_equivalent(version)


@pytest.mark.parametrize("version", INVALID_VERSIONS)
def test_invalid_versions_raise(version: str) -> None:
    with pytest.raises((ValueError, InvalidVersion)):
        CoreVersion(version)
    with pytest.raises(InvalidVersion):
        PackagingVersion(version)


def test_sort_order_matches_packaging() -> None:
    candidates = [
        "1.0.dev1",
        "1.0a1",
        "1.0b1",
        "1.0rc1",
        "1.0",
        "1.0.post1",
        "1.0+abc",
        "1.0+abc.1",
        "1.0+abc.2",
        "1.0+abc.a",
        "1!0.9",
        "2.0.dev1",
        "2.0",
        "1.0.0",
    ]

    expected = [str(PackagingVersion(v)) for v in sorted(candidates, key=PackagingVersion)]
    actual = [str(v) for v in sorted(CoreVersion(v) for v in candidates)]
    assert actual == expected


def test_sorted_versions_fixture_is_sorted() -> None:
    core_versions = [CoreVersion(v) for v in SORTED_VERSIONS]
    packaging_versions = [PackagingVersion(v) for v in SORTED_VERSIONS]

    assert core_versions == sorted(core_versions)
    assert packaging_versions == sorted(packaging_versions)


def test_comparison_equivalence_sample_pairs() -> None:
    pairs = [
        ("1.0", "1.0.0"),
        ("1.0.dev1", "1.0a1"),
        ("1.0rc1", "1.0"),
        ("1.0", "1.0.post1"),
        ("1.0+abc", "1.0+abc.1"),
        ("1.0+abc", "1.0+abc.a"),
    ]

    for left, right in pairs:
        l_core = CoreVersion(left)
        r_core = CoreVersion(right)
        l_pkg = PackagingVersion(left)
        r_pkg = PackagingVersion(right)

        assert (l_core < r_core) == (l_pkg < r_pkg)
        assert (l_core <= r_core) == (l_pkg <= r_pkg)
        assert (l_core == r_core) == (l_pkg == r_pkg)
        assert (l_core != r_core) == (l_pkg != r_pkg)
        assert (l_core > r_core) == (l_pkg > r_pkg)
        assert (l_core >= r_core) == (l_pkg >= r_pkg)


def test_hash_consistent_with_equality() -> None:
    a = CoreVersion("1.0")
    b = CoreVersion("1.0.0")
    assert a == b
    assert hash(a) == hash(b)

    c = CoreVersion("1+01")
    d = CoreVersion("1+1")
    assert c == d
    assert hash(c) == hash(d)
