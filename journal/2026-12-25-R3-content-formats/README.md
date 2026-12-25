# R3: content formats

Did: opened one sample of each content type from the Wine install (PNG/JPEG gallery files, a `.sm2t`, an `.izp`, a `.jpi`, `.dat` files, a saved `.sbm`) with `file`, `od`, `unzip`; read the template XML. Result in `research/content-formats.md`: no custom binary formats; ZIP, XML, PNG, JPEG only.
Dumps are in git-ignored `context/dumps/r3/`.
Filed: F5 gallery reader, F6 template reader, F7 project XML reader, R9 remaining checks in the app.
Failed/skipped: `xxd` missing (used `od`). Spec review skipped (diff small, no long brief).

## Not verified
- Hints Of Autumn `.sbm`, other `.izp` files, audio, lexicon files, UPX `.dat` files were not opened.
- Object types, z-order, shape mask polarity, folder-icon role: not checked in the running app.
- Booster-pack archive format: no sample here.
