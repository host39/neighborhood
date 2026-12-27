# Neighborhood Brand Guide

Neighborhood is a self-hosted app for running a residential community. The logo is a fan of three passes: the front one, in **Leaf** green, carries a check and a scan code, with a mint and a deep green pass behind it. Headings use Outfit and body text uses Inter.

In the repo, this guide and its folders live in `docs/brand/`.

## What's Inside

Files ending in `-light` or `-white` are for dark backgrounds.

- `logo/svg` and `logo/png`: the logo in every form. PNGs are 1024 px for square files and 4x for wide ones.
  - `neighborhood-icon`: the logo, with no square behind it. The default everywhere.
  - `neighborhood-icon-square` and `-square-dark`: the logo on a light or a dark rounded square, for sites and stores that need one.
  - `neighborhood-wordmark` and `-light`: "Neighborhood" in Outfit SemiBold, outlined.
  - `neighborhood-lockup` and `-light`: logo plus wordmark, for headers and store pages.
  - `neighborhood-monochrome` and `-white`: one colour on transparent, for print and stamps.
  - `neighborhood-favicon`: the fan with one large check, which reads at 16 px.
  - `neighborhood-maskable`: the logo inside the safe zone of a maskable icon.
- `icons`: `icon-16` to `icon-1024` PNGs, `icon-square-512` and `-1024` (light and dark), `favicon.ico` (16, 32, 48), `favicon.svg`, `apple-touch-icon-180.png` and `.svg`, `android-chrome-192` and `-512`, `maskable.svg` and `maskable-192` and `-512`, `monochrome.svg` and `monochrome-432.png`.
- `social`: `github-avatar-500` and `banner-1280x640`, as SVG and PNG.
- `colors`: `tokens.css` (CSS `light-dark()` variables), `tokens.json`, `palette.svg` and `palette.png`.
- `scripts/neighborhood-build-kit.py`: builds the logos, icons, social images and colours. `python3 neighborhood-build-kit.py OUT_DIR Outfit.ttf Inter-Medium.otf` (needs fonttools, cairosvg and Pillow).

## Quick Use

Repo social preview: Settings, General, Social preview, upload `social/banner-1280x640.png`.

The web app holds copies of these files:

- `apps/web/public`: `favicon.ico`, `favicon.svg`, `android-chrome-192.png`, `android-chrome-512.png`, `maskable-512.png` and `monochrome.svg` from `icons`, and `apple-touch-icon.png` from `icons/apple-touch-icon-180.png`.
- `apps/web/src/assets/images/neighborhood-icon.svg` from `logo/svg`.

README header:

```html
<div align="center">

<img src="docs/brand/logo/svg/neighborhood-icon.svg" width="88" height="88" alt="" />

# Neighborhood

</div>
```

## Rules

- Clear space around the logo is at least an eighth of its width.
- Use the logo without a square unless a site or store needs one.
- Smallest sizes: logo 16 px (use the favicon files at 48 px and below), lockup 120 px wide.
- In text, write "Neighborhood" with a capital N, in US spelling. The org is "Host39", and "homelab" is one word.
- Use the files as they are. Don't stretch, rotate, add shadows or gradients, or recolour outside the palette.

## Colour

| Name | Hex | Use |
| --- | --- | --- |
| Leaf | #16A34A | The front pass (artwork only, never text) |
| Mint | #A7F3D0 | The left pass |
| Deep | #15803D | The right pass |
| Cloud | #F8FAFC | Light square, page background |
| Slate | #334155 | Wordmark |
| Green text | #15803D | App accent on light: buttons, links |
| Green on dark | #4ADE80 | App accent on dark |
| Night | #0F172A | Dark backgrounds |

`colors/tokens.css` also has status colours for gate and billing screens: approved, pending and denied.

## Type

- Headings: Outfit SemiBold (600).
- Body and interface: Inter, 400 and 500.
- The wordmark is outlined, so it needs no font installed.

## Branding Permissions

See [BRANDING.md](../../BRANDING.md) for logo and icon reuse, including in forks.
