"""Resolve the opener of a specific Noumena Gitea pull request and head."""
import argparse
import re
import sys

sys.dont_write_bytecode = True

from gitea import Gitea, REPO, token


def author(api, number, head):
    if not 0 < number <= 2**63 - 1 or not re.fullmatch(r"[0-9a-f]{40}", head):
        raise ValueError("expected a PR number and full head commit SHA")
    result = api.api("GET", f"/pulls/{number}")
    try:
        login = result["user"]["login"]
        repo = result["base"]["repo"]["full_name"]
        result_head = result["head"]["sha"]
        result_number = result["number"]
    except (KeyError, TypeError):
        raise ValueError("Gitea returned incomplete PR identity") from None
    if (type(result_number) is not int or result_number != number or result_head != head
            or not isinstance(repo, str) or repo.casefold() != REPO.casefold()
            or not isinstance(login, str) or not re.fullmatch(r"[A-Za-z0-9_.-]{1,100}", login)):
        raise ValueError("Gitea PR identity does not match the requested repository and head")
    return login


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--number", required=True, type=int)
    parser.add_argument("--head", required=True)
    opts = parser.parse_args()
    try:
        print(author(Gitea(token("GITEA_PR_TOKEN")), opts.number, opts.head))
    except (OSError, ValueError) as exc:
        parser.exit(1, f"Gitea PR: {exc}\n")


if __name__ == "__main__":
    main()
