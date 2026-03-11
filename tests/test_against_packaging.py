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
