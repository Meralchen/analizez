#!/usr/bin/env python3
"""Return the next alpha version: 0.a -> 0.b ... 0.z -> 1.a.

A numeric suffix counts as a patch: 0.r2 -> 0.r3. Without a suffix the letter
moves on after z: 0.z -> 1.a.
"""
import sys

value = sys.argv[1].strip() if len(sys.argv) > 1 else ""
parts = value.split(".")
if len(parts) != 2 or not parts[0].isdigit():
    raise SystemExit(f"Ungültige Alpha-Version: {value!r}")

number = int(parts[0])
suffix = parts[1].lower()
letter = suffix[:1]
patch = suffix[1:]
if len(letter) != 1 or letter not in "abcdefghijklmnopqrstuvwxyz":
    raise SystemExit(f"Ungültiger Buchstabe: {letter!r}")
if patch and not patch.isdigit():
    raise SystemExit(f"Ungültiger Zusatz: {patch!r}")

if patch:
    print(f"{number}.{letter}{int(patch) + 1}")
elif letter == "z":
    print(f"{number + 1}.a")
else:
    print(f"{number}.{chr(ord(letter) + 1)}")
