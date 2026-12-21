// Generates the 1200x630 Open Graph images for each app page into
// public/images/apps/<slug>/og-image.png (see optimize-images.sh for why
// public/). Re-run after adding an app or changing a name/description (keep
// APPS in sync with src/apps.rs):
//
//   cd scripts && npm install && npm run og-images

import { chromium } from "playwright";
import { readFileSync } from "fs";
import { dirname, join } from "path";
import { fileURLToPath } from "url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const APPS = [
  { slug: "redfin", name: "Redfin", description: "The native Jellyfin music player" },
  { slug: "guitar-tuner", name: "Guitar Tuner", description: "A simple, accurate guitar tuner." },
  { slug: "peg-puzzle-classic", name: "Peg Puzzle Classic", description: "The classic peg solitaire puzzle game." },
];

const html = ({ slug, name, description }) => {
  const icon = readFileSync(join(root, `assets/apps/${slug}/icon.png`)).toString("base64");
  return `<!DOCTYPE html>
<html><body style="margin: 0">
  <div style="
    width: 1200px; height: 630px; box-sizing: border-box; background: #000;
    display: flex; flex-direction: column; justify-content: center;
    padding: 80px 100px; gap: 40px;
    font-family: -apple-system, BlinkMacSystemFont, 'SF Pro Display', system-ui, sans-serif;
  ">
    <img src="data:image/png;base64,${icon}" width="160" height="160" style="border-radius: 36px">
    <div style="display: flex; flex-direction: column; gap: 16px">
      <span style="color: #fff; font-size: 96px; font-weight: 700; line-height: 1; letter-spacing: -2px">${name}</span>
      <span style="color: #fff; font-size: 48px; font-weight: 400; opacity: 0.85">${description}</span>
    </div>
  </div>
</body></html>`;
};

const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });
for (const app of APPS) {
  await page.setContent(html(app));
  const out = join(root, `public/images/apps/${app.slug}/og-image.png`);
  await page.screenshot({ path: out });
  console.log("wrote", out);
}
await browser.close();
