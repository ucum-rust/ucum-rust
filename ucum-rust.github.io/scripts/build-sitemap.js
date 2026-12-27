// Write sitemaps for the prerendered site, after `vite build`:
//
//   build/sitemap.xml            every page, with hreflang alternates
//   build/<locale>/sitemap.xml   that locale's pages
//
// Pages are found by walking build/ for index.html, so the sitemaps always
// match what is published.
//
//   node scripts/build-sitemap.js [build-dir]

import { readdirSync, writeFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';

const SITE = 'https://ucum-rust.github.io';
const build = process.argv[2] ?? 'build';

function walk(dir, out = []) {
	for (const entry of readdirSync(dir, { withFileTypes: true })) {
		const path = join(dir, entry.name);
		if (entry.isDirectory()) {
			if (!['_app', 'apt', 'themes'].includes(entry.name)) walk(path, out);
		} else if (entry.name === 'index.html') {
			out.push(path);
		}
	}
	return out;
}

const xml = (text) =>
	text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

const LOCALE = /^\/([a-z]{2,3}-(?:[a-z]{2}|\d{3}))(\/.*)$/;
const hreflang = (code) => code.replace(/-([a-z]{2})$/, (_, region) => `-${region.toUpperCase()}`);

/** '/zh-cn/units/' → { locale: 'zh-cn', subpath: '/units/' }; root pages have no locale. */
const split = (path) => {
	const match = path.match(LOCALE);
	return match ? { locale: match[1], subpath: match[2] } : { locale: null, subpath: path };
};

const paths = walk(build)
	.map((file) => '/' + relative(build, file).split(sep).join('/').replace(/index\.html$/, ''))
	.sort();

const locales = [...new Set(paths.map((path) => split(path).locale).filter(Boolean))].sort();

const entry = (path) => {
	const { subpath } = split(path);
	const alternates = locales
		.filter((code) => paths.includes(`/${code}${subpath}`))
		.map((code) => `\t\t<xhtml:link rel="alternate" hreflang="${hreflang(code)}" href="${xml(SITE + '/' + code + subpath)}" />`);
	if (paths.includes(subpath)) {
		alternates.push(`\t\t<xhtml:link rel="alternate" hreflang="x-default" href="${xml(SITE + subpath)}" />`);
	}
	return `\t<url>\n\t\t<loc>${xml(SITE + encodeURI(path))}</loc>\n${alternates.join('\n')}\n\t</url>`;
};

const urlset = (entries) =>
	`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${entries.join('\n')}
</urlset>
`;

writeFileSync(join(build, 'sitemap.xml'), urlset(paths.map(entry)));
for (const code of locales) {
	const own = paths.filter((path) => split(path).locale === code);
	writeFileSync(join(build, code, 'sitemap.xml'), urlset(own.map(entry)));
}
console.log(`wrote sitemap.xml (${paths.length} pages) and ${locales.length} locale sitemaps`);
