#!/usr/bin/env python3
"""Compatibility entry point for the brand assets.

Every icon and web logo is rendered from the two approved SVGs by
`scripts/gen_brand_assets.py`. Keep one renderer so a release cannot get a
different icon than the local build.
"""
from gen_brand_assets import main

if __name__ == "__main__":
    main()
