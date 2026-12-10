# analizez brand files

The two SVGs in this folder are the approved masters. Do not edit their geometry or colours.

| File | Ink | Use on |
| --- | --- | --- |
| `logo-black-version-hd.svg` | white `#ffffff` | dark surfaces |
| `logo-white-version-hd.svg` | dark `#121518` | light surfaces |

The file names describe the surface, not the ink. The green dot is always `#14b885`.

`python scripts/gen_icons.py` copies the masters to `web/`, then renders every PNG and ICO from the same 512 x 512 mask geometry with Pillow. `python scripts/check_logo.py` checks sizes, transparency, the green dot and the exact SVG bytes.
