<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import LocalePicker from '@lilydesignsystem/svelte-locale-picker';
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { shareTargets } from '#lib/share-targets.js';
	import { ucumTable } from '#lib/units.js';
	import { ui, fmt } from '#lib/i18n.js';
	import {
		DEFAULT_LOCALE,
		LOCALES,
		LOCALE_LABELS,
		bcp47,
		isLocale,
		isRtl,
		prefix
	} from '#lib/locales.js';

	let { children } = $props();

	const SITE = 'https://ucum-rust.github.io';
	const year = new Date().getFullYear();

	// The locale comes from the URL: /<locale>/… or, with no prefix, the default.
	const rooted = $derived(!isLocale(page.params.locale));
	const locale = $derived(isLocale(page.params.locale) ? page.params.locale : DEFAULT_LOCALE);
	const t = $derived(ui(locale));
	const base = $derived(prefix(locale, rooted));

	/** The path below the locale prefix: '/' or '/units/'. */
	const subpath = $derived(rooted ? page.url.pathname : page.url.pathname.slice(base.length) || '/');

	const onUnits = $derived(subpath.startsWith('/units'));

	$effect(() => {
		document.documentElement.lang = bcp47(locale);
		document.documentElement.dir = isRtl(locale) ? 'rtl' : 'ltr';
	});

	// Every locale has the same pages, so switching swaps the prefix. The
	// picker also reports the current value when it mounts; that is not a
	// choice, so only a different locale navigates.
	function switchLocale(next: string) {
		if (!isLocale(next) || next === locale) return;
		goto(`/${next}${subpath}`);
	}
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>{page.data.title}</title>
	<link rel="canonical" href="{SITE}{rooted ? '' : `/${locale}`}{subpath}" />
	{#each LOCALES as code (code)}
		<link rel="alternate" hreflang={bcp47(code)} href="{SITE}/{code}{subpath}" />
	{/each}
	<link rel="alternate" hreflang="x-default" href="{SITE}{subpath}" />
</svelte:head>

<SkipLink href="#content" label={t.skipToContent} />

<Header label={t.siteHeader}>
	<div class="container">
		<a class="brand" href="{base}/">
			ucum-rust <small>{t.brandTagline}</small>
		</a>
		<div class="header-right">
			<NavigationMenu label={t.navPrimary}>
				<a href="{base}/" aria-current={!onUnits ? 'page' : undefined}>{t.navOverview}</a>
				<a href="{base}/units/" aria-current={onUnits ? 'page' : undefined}>{t.navUnits}</a>
				<a href="https://docs.rs/ucum-rust">{t.navApiDocs}</a>
				<a href="https://github.com/ucum-rust/ucum-rust">GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<LocalePicker
					label={t.pickerLanguage}
					locales={[...LOCALES]}
					value={locale}
					localeLabels={LOCALE_LABELS}
					onChange={switchLocale}
				/>
				<ThemePicker
					label={t.pickerTheme}
					themesUrl="/themes"
					themes={['light', 'dark']}
					detectFromSystem
					storageKey="ucum-rust-theme"
				/>
				<TextSizePicker
					label={t.pickerTextSize}
					sizes={['small', 'medium', 'large', 'x-large']}
					storageKey="ucum-rust-text-size"
				/>
				<SharePicker
					label={t.pickerShare}
					url={page.url.href}
					title={page.data.title}
					targets={shareTargets}
					copyLabel={t.shareCopyLink}
					copiedLabel={t.shareCopied}
					copyFailedLabel={t.shareCopyFailed}
				/>
			</div>
		</div>
	</div>
</Header>

{@render children()}

<Footer label={t.siteFooter}>
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/ucum-rust">ucum-rust</a>
			· {@html t.footerLicenseHtml}
		</p>
		<p class="notice">
			{fmt(t.footerData, { version: ucumTable.ucumVersion, date: ucumTable.revisionDate })}
			<span lang="en">{ucumTable.notice}</span>
		</p>
		<p class="notice">{t.footerIndependent}</p>
	</div>
</Footer>
