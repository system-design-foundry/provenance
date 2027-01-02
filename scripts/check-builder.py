#!/usr/bin/env python3
"""Verify the exact canonical Builder cache without fetching or modifying it."""
from pathlib import Path
from builder_dependency import verify

if __name__ == "__main__":
    verify(Path(__file__).resolve().parents[1])
