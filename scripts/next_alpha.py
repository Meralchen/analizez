#!/usr/bin/env python3
"""Return the next alpha version: 0.a -> 0.b ... 0.z -> 1.a."""
import sys

value = sys.argv[1].strip() if len(sys.argv) > 1 else ""
parts = value.split(".")
if len(parts) != 2 or not parts[0].isdigit() or len(parts[1]) != 1:
    raise SystemExit(f"Ungültige Alpha-Version: {value!r}")

number = int(parts[0])
letter = parts[1].lower()
if letter not in "abcdefghijklmnopqrstuvwxyz":
    raise SystemExit(f"Ungültiger Buchstabe: {letter!r}")

if letter == "z":
    print(f"{number + 1}.a")
else:
    print(f"{number}.{chr(ord(letter) + 1)}")
