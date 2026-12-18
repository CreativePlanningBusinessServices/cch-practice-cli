#!/usr/bin/env python3
"""Regenerates docs/api-inventory.md from the catalog embedded in the CLI.

Usage: scripts/inventory.py [path-to-cch-practice-cli]   (default: target/debug/cch-practice-cli)
"""

import json
import pathlib
import subprocess
import sys

EXPORTED_ON = "2026-12-18"


def main() -> None:
    binary = sys.argv[1] if len(sys.argv) > 1 else "target/debug/cch-practice-cli"
    listing = run_json(binary, "api", "list")
    lines = header_lines(listing)
    for api in listing["apis"]:
        lines += api_section(binary, api)
    output_path = pathlib.Path("docs/api-inventory.md")
    output_path.parent.mkdir(exist_ok=True)
    output_path.write_text("\n".join(lines) + "\n")
    print(f"wrote {output_path} ({len(lines)} lines)")


def header_lines(listing: dict) -> list[str]:
    lines = [
        "# API inventory",
        "",
        "Every API listed at <https://developers.cchaxcess.com/apis> and every operation the portal",
        f"publishes for it, as exported on {EXPORTED_ON} while signed in to the portal. This file is",
        "generated from the catalog the CLI embeds: regenerate it with `scripts/inventory.py` after",
        "editing `catalog/`.",
        "",
        f"**{listing['apiCount']} APIs, {listing['operationCount']} operations.** Each row is callable as",
        "`cch-practice-cli <api> <operation>`.",
        "",
        "| # | API | CLI name | Type | Gateway path | Operations |",
        "| ---: | --- | --- | --- | --- | ---: |",
    ]
    for index, api in enumerate(listing["apis"], start=1):
        lines.append(
            f"| {index} | {display_name(api)} | `{api['api']}` | {api['type']} "
            f"| `{api['basePath']}` | {api['operationCount']} |"
        )
    lines += [
        "",
        "The two Audit Engagement APIs are GraphQL: they have no REST operations, and the CLI",
        "exposes each as `<api> query --query <document>`.",
    ]
    return lines


def api_section(binary: str, api: dict) -> list[str]:
    lines = ["", f"## {display_name(api)} (`{api['api']}`)", "", api["description"], ""]
    if api["type"] == "graphql":
        lines.append(
            f"GraphQL endpoint: `POST {api['basePath']}/{api['version']}`. "
            f"Command: `cch-practice-cli {api['api']} query`."
        )
        return lines
    detail = run_json(binary, "api", "ops", api["api"])
    lines += ["| Operation | Method | Path | Title |", "| --- | --- | --- | --- |"]
    for operation in detail["operations"]:
        lines.append(
            f"| `{operation['operation']}` | {operation['method']} "
            f"| `{escape(operation['path'])}` | {escape(operation['title'])} |"
        )
    return lines


def display_name(api: dict) -> str:
    return f"{api['name']} {api['version']}" if api["version"] else api["name"]


def escape(cell: str) -> str:
    return cell.replace("|", "\\|")


def run_json(binary: str, *arguments: str) -> dict:
    completed = subprocess.run([binary, *arguments], capture_output=True, text=True, check=True)
    return json.loads(completed.stdout)


if __name__ == "__main__":
    main()
