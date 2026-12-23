"""Reads API keys from .env.secrets without ever printing them."""
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def key(name: str) -> str:
    """The value of `name` from the environment or .env.secrets."""
    if name in os.environ:
        return os.environ[name]
    for line in (ROOT / ".env.secrets").read_text().splitlines():
        found, _, value = line.partition("=")
        if found.strip() == name:
            return value.strip().strip("\"'")
    raise SystemExit(f"{name} is not set in .env.secrets")
