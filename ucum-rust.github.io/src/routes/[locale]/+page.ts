import { LOCALES } from '#lib/locales.js';

// One prerendered home page per locale.
export const entries = () => LOCALES.map((locale) => ({ locale }));
