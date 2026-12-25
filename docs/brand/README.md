# Neighborhood Brand Guide

Neighborhood is a self-hosted app for running a residential community. Its look is light and friendly: a Cloud tile, Slate for the neighboring houses and the wordmark, and one fresh colour, **Leaf**, for the resident's own home. Headings use Outfit and body text uses Inter.

In the repo, this guide and its folders live in `docs/brand/`.

## Logo

The mark is three houses side by side. The middle one, in Leaf with a door, is the resident's home; the two on either side, in Slate with a window each, are the neighbors. A small gap keeps each house separate. It sits on a light Cloud tile with a soft Slate edge.

## What's inside

Files ending in `-light` or `-white` are for dark backgrounds.

- `logo/svg` and `logo/png`: the logo in every form. PNGs are 1024 px for square files and 4x for wide ones.
  - `neighborhood-icon`: the app icon. Cloud tile, three houses. Default everywhere, on light and dark backgrounds.
  - `neighborhood-icon-dark`: Slate tile, for apps or stores that need a dark icon.
  - `neighborhood-wordmark` / `-light`: "neighborhood" in Outfit SemiBold, outlined.
  - `neighborhood-lockup` / `-light`: icon plus wordmark, for headers, the README and store pages.
  - `neighborhood-monochrome` / `-white`: one colour on transparent, for print and stamps.
- `icons`: `icon-16` to `icon-1024` PNGs, `favicon.ico` (16, 32, 48), `favicon.svg` (one big Leaf house with a door, so it reads at 16 px), `apple-touch-icon-180.png` and `.svg` (full bleed, iOS rounds it), `android-chrome-192/512.png`, `maskable.svg` and `maskable-192/512.png` (mark inside the 80% safe zone), `monochrome.svg` and `monochrome-432.png` (Android themed icon).
- `social`: `github-avatar-500` and `banner-1280x640` (repo social preview, README header), SVG and PNG.
- `colors`: `tokens.css` (CSS `light-dark()` variables), `tokens.json`, `palette.svg` and `palette.png`.
- `scripts/neighborhood-build-kit.py`: builds every file above from one geometry. `python3 neighborhood-build-kit.py OUT_DIR Outfit.ttf Inter-Medium.otf` (needs fonttools, cairosvg and Pillow; Outfit is the variable font from google/fonts).

## Quick use

Repo social preview: Settings, General, Social preview, upload `social/banner-1280x640.png`.

Web `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
<link rel="manifest" href="/manifest.webmanifest">
```

Web manifest icons:

```json
"icons": [
  { "src": "/android-chrome-192.png", "sizes": "192x192", "type": "image/png" },
  { "src": "/android-chrome-512.png", "sizes": "512x512", "type": "image/png" },
  { "src": "/maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" },
  { "src": "/monochrome.svg", "sizes": "any", "type": "image/svg+xml", "purpose": "monochrome" }
]
```

README header:

```html
<div align="center">

<img src="docs/brand/logo/svg/neighborhood-icon.svg" width="88" height="88" alt="" />

# Neighborhood

</div>
```

### Rules

- Clear space around the icon is at least a quarter of its width.
- Smallest sizes: icon 16 px (use `icons/favicon.svg` at 48 px and below), lockup 120 px wide.
- The wordmark is lowercase ("neighborhood"). In running text the name is "Neighborhood", in US spelling. The org is always "Host39", capital H, and "homelab" is one word.
- Use the files as they are. Don't stretch, rotate, add shadows or gradients, or recolour outside the palette.
- Keep the middle house taller than the other two. Only the middle house is Leaf.

## Colour

| Name | Hex | Use |
| --- | --- | --- |
| Cloud | #F8FAFC | Tile, page background |
| Slate | #334155 | Neighbouring houses, wordmark |
| Leaf | #16A34A | The middle house (artwork only, never text) |
| Green text | #15803D | App accent on light: buttons, links |
| Green on dark | #4ADE80 | App accent on dark |
| Night | #0F172A | Dark backgrounds |

`colors/tokens.css` also has status colours for gate and billing screens: approved (green), pending (amber) and denied (red). Every text token is 4.5:1 or more on its canvas and surface. Leaf stays in artwork, since it is under 4.5:1 on light backgrounds.

## Type

- Headings: Outfit SemiBold (600).
- Body and interface: Inter, 400 and 500.
- The wordmark is outlined, so it needs no font installed.

## Trademark

The Neighborhood™ name and logo are trademarks of this project. The repository's license does not cover them or the image files in this folder, and nobody may use them for another project. See [TRADEMARKS.md](../../TRADEMARKS.md).
