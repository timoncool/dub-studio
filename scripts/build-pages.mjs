// Renders docs/donate.html and docs/donate-img from the donation page every studio site shares
// (studio-hub/site/donate). The rest of the Dub Studio site is written by hand in docs/index.html;
// the donation page takes its look (styles, icon, logo) from there.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const docs = join(dirname(fileURLToPath(import.meta.url)), '..', 'docs');
const DONATE_MODULE = join(process.env.STUDIO_HUB_DIR || join(docs, '..', '..', 'studio-hub'), 'site', 'donate', 'donate.mjs');
if (!existsSync(DONATE_MODULE)) throw new Error(`[ERROR] ${DONATE_MODULE} not found: set STUDIO_HUB_DIR to the studio-hub checkout`);
const { donatePage, syncDonateImages } = await import(pathToFileURL(DONATE_MODULE).href);

const index = readFileSync(join(docs, 'index.html'), 'utf8');
const pick = (re, what) => {
  const found = index.match(re);
  if (!found) throw new Error(`[ERROR] docs/index.html has no ${what}`);
  return found;
};
const siteCss = pick(/<style>([\s\S]*?)<\/style>/, '<style> block')[1];
const icon = pick(/<link rel="icon"[^>]*>/, 'icon link')[0];
const logo = pick(/<a class="logo"[^>]*>[\s\S]*?<\/a>/, 'logo link')[0].replace(/href="[^"]*"/, 'href="./"');

const page = donatePage({
  app: 'dub',
  title: 'Support the work · Dub Studio',
  canonical: 'https://timoncool.github.io/dub-studio/donate.html',
  icon,
  siteCss,
  tokens: '--line:var(--border);--line2:#343a44;--bg2:var(--bg);--ink:var(--text);--body:#c5ccd6;--mut:var(--muted);--faint:#6b7380;--accent-ink:var(--accent);--accent-soft:rgba(198,242,78,.12);--accent-line:rgba(198,242,78,.34);',
  header: (lang) => `<header><div class="wrap">
  ${logo}
  <nav>
    <a href="https://github.com/timoncool/dub-studio">GitHub</a>
    <div class="donate-lang">
${lang}
    </div>
  </nav>
</div></header>`,
});
writeFileSync(join(docs, 'donate.html'), page, 'utf8');
console.log(`[OK] docs/donate.html, docs/donate-img (${syncDonateImages(docs).length} pictures)`);
