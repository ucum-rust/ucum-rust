import type { LayoutLoad } from './$types';
import { ui } from '#lib/i18n.js';
import { DEFAULT_LOCALE } from '#lib/locales.js';

// Prerender every route to a static file for the adapter-static / GitHub Pages build.
export const prerender = true;

// Every page is a directory (`/zh-cn/units/` → zh-cn/units/index.html), so
// GitHub Pages serves locale URLs with their trailing slash.
export const trailingSlash = 'always';

// `page.data.title` convention: every route's `data` carries a `title`, so
// layout-level UI (the <svelte:head> tag, SharePicker's shared title) reads
// one source. Locale layouts and pages override it with their own.
export const load: LayoutLoad = () => {
	return {
		title: ui(DEFAULT_LOCALE).siteTitle
	};
};
