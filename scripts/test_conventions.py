"""The repo's commit-message and branch-name conventions (docs/contributing/git.md)."""

from __future__ import annotations

import pytest

import conventions as c


@pytest.mark.parametrize(
    "message",
    [
        "feat: add integers",
        "fix(machine): keep the fuel a nested run gives back",
        "feat(snapshot)!: write a format version",
        "docs: explain budgets\n\nA body explaining why.\n\nRefs: #12",
        # What git writes or drops itself isn't the author's to format.
        "feat: add it\n# Please enter the commit message",
        'Merge branch "feat/x"',
        "fixup! feat: add it",
    ],
)
def test_accepts_a_conventional_message(message: str) -> None:
    assert c.check_commit_message(message) == []


@pytest.mark.parametrize(
    ("message", "problem"),
    [
        ("", "empty"),
        ("add integers", "type"),
        ("feature: add integers", "type"),
        ("Feat: add it", "type"),
        ("feat:add it", "type"),
        ("feat: ", "description"),
        ("feat(Machine): add it", "scope"),
        ("feat: " + "x" * 80, "72"),
        ("feat: subject\nno blank line before the body", "blank line"),
        ("feat: ends with a period.", "period"),
    ],
)
def test_refuses_any_other_message_with_a_reason(message: str, problem: str) -> None:
    [found] = c.check_commit_message(message)
    assert problem in found


def test_refuses_a_fixup_that_would_land() -> None:
    assert c.check_commit_message("fixup! feat: add it", strict=True)


@pytest.mark.parametrize("name", ["main", "feat/integers", "feat/m1/text", "release/0.1.0"])
def test_accepts_a_conventional_branch(name: str) -> None:
    assert c.check_branch_name(name) == []


@pytest.mark.parametrize(
    "name", ["master", "feature/x", "feat/", "feat/Has-Caps", "feat/under_score", "feat/a--b"]
)
def test_refuses_any_other_branch(name: str) -> None:
    assert c.check_branch_name(name)


@pytest.mark.parametrize("kind", c.TYPES)
def test_each_type_serves_messages_and_branches(kind: str) -> None:
    assert c.check_commit_message(f"{kind}: do a thing") == []
    assert c.check_branch_name(f"{kind}/do-a-thing") == []
