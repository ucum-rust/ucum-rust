import type { PageLoad } from './$types';
import { ui } from '#lib/i18n.js';
import { DEFAULT_LOCALE } from '#lib/locales.js';

export const load: PageLoad = () => ({ title: ui(DEFAULT_LOCALE).unitsTitle });
