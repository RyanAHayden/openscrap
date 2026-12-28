# Licence and provenance: built-in photo shapes

These shapes come with openscrap. They are in `Gallery/Images/Shapes`.

## Licence

- Made for openscrap.
- Dedicated to the public domain under CC0 1.0: https://creativecommons.org/publicdomain/zero/1.0/
- Anyone may copy, change and use them, for any purpose.

## Where they came from

- Every shape is drawn by code: from curves and lines, or from a formula worked out pixel by pixel (the Faded set).
  - Soft Heart, in the Faded set, is a blurred path.
- `src/builtin_content/shapes.rs` draws each one, with `src/builtin_content/faded.rs` (a child module of it) for the Faded set.
  - It writes each shape as an 8-bit grey PNG.
- Each set's icon (`_sbmax.jpg`) is drawn the same way.
- No photos went in.
- No fonts went in.
- No clipart went in.
- No AI image generator output went in.
- No other artwork went in.
- The drawing code was written by Claude, an AI coding agent, for this project.
- Nothing was copied or traced from Scrapbook MAX! 2.
- Nothing was looked at in Scrapbook MAX! 2 to make them.

## How to redraw

- Redraw every shape and icon:
  - `cargo test --test builtin_shapes -- --ignored write_the_shapes`

## Pictures by set

### Basic

- Arch
- Circle
- Diamond
- Half Circle
- Hexagon
- Octagon
- Oval Tall
- Oval
- Parallelogram
- Pentagon
- Pill
- Plus
- Quarter Circle
- Rounded Rectangle Tall
- Rounded Rectangle
- Rounded Square
- Triangle

### Faded

- Fade All Light
- Fade All Light Tall
- Fade All Medium
- Fade All Medium Tall
- Fade All Wide
- Fade All Wide Tall
- Fade Bottom
- Fade Brushed
- Fade Corner Bottom Left
- Fade Corner Bottom Right
- Fade Corner Top Left
- Fade Corner Top Right
- Fade Left
- Fade Misty
- Fade Right
- Fade Sides
- Fade Speckled
- Fade Top
- Fade Top And Bottom
- Soft Circle
- Soft Heart
- Soft Oval Tall
- Soft Rounded Rectangle
- Soft Square

### Fancy

- Badge
- Burst Fine
- Burst
- Daisy
- Flower
- Heart Pair
- Heart
- Lantern
- Pebble
- Quatrefoil
- Rosette
- Shield
- Sparkle
- Star Rounded
- Star Six Point
- Star

### Frames

- Brush Strokes
- Deckled Edge
- Film Strip
- Inner Line
- Plaque
- Polaroid
- Postage Stamp
- Scalloped Oval
- Scalloped Rectangle
- Scalloped Square
- Soft Oval
- Soft Rectangle
- Ticket
- Torn Edges Tall
- Torn Edges
- Torn Strip
- Wavy Edge
- Window Panes
- Zigzag Edge

### Objects

- Butterfly
- Cloud
- Crown
- Drop
- Gift Tag Tall
- Gift Tag
- Hot Air Balloon
- House
- Leaf Lobed
- Leaf
- Moon
- Paw Print
- Pennant
- Pine Tree
- Puzzle Piece
- Ribbon Banner
- Round Tag
- Speech Bubble Box
- Speech Bubble Round
- Sun
- Swallowtail Banner
- Thought Bubble
