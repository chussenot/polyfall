# The opening splash

`bash-games-logo.svg` is the Bash Games logo, the studio's mark, as its owner supplied it: an
animated SVG (640 by 360) that plays for about 4 s and then holds still. It is kept here
unmodified, as the source of the frames.

`bash-games-logo.frames` is what the game embeds and plays (`src/splash.rs`): the SVG drawn by a
browser at 1280 by 720, one frame every 25.4 ms (the running cat's own pose period) for 4.5 s.
Each frame is stored as the difference from the one before, PNG-encoded, plus the last frame
whole. It is the same file Arkanoid ships; the export script and the packer live there
(`scripts/splash-frames.js`, `src/bin/pack_splash.rs`).

The sting is `logo()` in `audio/sfx.py`, timed to the picture: the six stamps at 1.05 s and every
0.3556 s after, the name drawn on the sixth.
