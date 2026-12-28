# Bundled fonts

These 15 families come with openscrap. Each file is named `<Family>-<Face>.ttf`. Each family has its licence file beside it.

| Family | Style | Faces | Licence | Licence file |
|---|---|---|---|---|
| Abril Fatface | editorial headline serif | Regular | SIL OFL 1.1 | AbrilFatface-OFL.txt |
| Amatic SC | tall narrow hand lettering | Regular, Bold | SIL OFL 1.1 | AmaticSC-OFL.txt |
| Bubblegum Sans | playful | Regular | SIL OFL 1.1 | BubblegumSans-OFL.txt |
| Cabin Sketch | hatched craft | Regular, Bold | SIL OFL 1.1 | CabinSketch-OFL.txt |
| Chewy | playful | Regular | Apache 2.0 | Chewy-LICENSE.txt |
| Courier Prime | monospace | Regular, Bold, Italic, Bold Italic | SIL OFL 1.1 | CourierPrime-OFL.txt |
| Crimson Text | editorial serif | Regular, Bold, Italic, Bold Italic | SIL OFL 1.1 | CrimsonText-OFL.txt |
| Great Vibes | formal script | Regular | SIL OFL 1.1 | GreatVibes-OFL.txt |
| Lato | clean sans | Regular, Bold, Italic, Bold Italic | SIL OFL 1.1 | Lato-OFL.txt |
| Pacifico | rounded brush | Regular | SIL OFL 1.1 | Pacifico-OFL.txt |
| Patrick Hand | neat handwriting | Regular | SIL OFL 1.1 | PatrickHand-OFL.txt |
| Permanent Marker | marker | Regular | Apache 2.0 | PermanentMarker-LICENSE.txt |
| Sacramento | thin script | Regular | SIL OFL 1.1 | Sacramento-OFL.txt |
| Satisfy | brush script | Regular | Apache 2.0 | Satisfy-LICENSE.txt |
| Special Elite | worn typewriter | Regular | Apache 2.0 | SpecialElite-LICENSE.txt |

## Source

- Taken unmodified from github.com/google/fonts.
- Commit: `d50d12f162efc7bde4ce60f64b03949c56c9f317`.
- OFL families come from `ofl/<family>`.
- Apache families come from `apache/<family>`.

## Adding a font

- Use static files only. No variable fonts. Text is measured and drawn at the font's default weight.
- Put the OFL or Apache licence file beside the font.
- Do not modify the font. The licence reserves font names for the original.
- Add the family to the list in `tests/builtin_fonts.rs`.
