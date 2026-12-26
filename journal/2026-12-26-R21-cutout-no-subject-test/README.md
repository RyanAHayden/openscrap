# R21: test on the mask for photos with no subject

## What R21 did

- Checked whether a simple test on the cut-out's mask can tell photos with no clear subject from good ones.
- Measured the ten install samples and a made gradient.
- Tried held-out pictures: mirrored and tight crops, install backgrounds, made gradients.

## Answer

Only partly. A share limit (under 2% or over 95% of the picture shown) catches hydrangea and the gradient, and refuses no good sample. The fix is filed as B17. Nothing tried separates lake-louise, river-bend or wave-watching.

The full table is in the F64a README, not copied here:
`/home/rycs/runs/openscrap/s3/journal/2026-12-26-F64a-cut-out-function/README.md`, section "R21: can a test on the mask spot photos with no subject?"

## What failed

- Colour model gap, colour overlap and saliency gap overlap between good and bad pictures.
- Outer edge: river-bend and wave-watching are only 4-6 points above sunflower.
- A made grey gradient reaches 64.5 on outer edge, so edge alone is too thin.
- Mirrored and cropped good samples show 21-68%, and their colour model gap falls to 8.0.
- Install backgrounds: several give no mask. Those with masks show 14-61%, so the share limit misses them.
- Made diagonal gradients give none, but horizontal and vertical ones show 56-84%.

## Not verified

- Other people's photos. Only the install's ten samples, its backgrounds and made pictures were tried.
- The proposed 2% floor on a real small subject.
- No comparison with Scrapbook MAX! 2. It has no such feature.
