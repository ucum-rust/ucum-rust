<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import '#lib/theme.css';
	import { SkipLink, Header, Footer, NavigationMenu } from '@lilydesignsystem/svelte-headless';
	import { ThemePicker } from '@lilydesignsystem/svelte-theme-picker';
	import { TextSizePicker } from '@lilydesignsystem/svelte-text-size-picker';
	import { SharePicker } from '@lilydesignsystem/svelte-share-picker';
	import { page } from '$app/state';
	import { shareTargets } from '#lib/share-targets.js';
	import { ucumTable } from '#lib/units.js';

	let { children } = $props();

	const year = new Date().getFullYear();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>{page.data.title}</title>
</svelte:head>

<SkipLink href="#content" label="Skip to content" />

<Header label="Site header">
	<div class="container">
		<a class="brand" href="/">
			ucum-rust <small>UCUM for Rust</small>
		</a>
		<div class="header-right">
			<NavigationMenu label="Primary">
				<a href="/" aria-current={page.url.pathname === '/' ? 'page' : undefined}>Overview</a>
				<a href="/units" aria-current={page.url.pathname.startsWith('/units') ? 'page' : undefined}
					>Units</a
				>
				<a href="https://docs.rs/ucum-rust">API docs</a>
				<a href="https://github.com/ucum-rust/ucum-rust">GitHub</a>
			</NavigationMenu>
			<div class="header-utilities">
				<ThemePicker
					label="Color theme"
					themesUrl="/themes"
					themes={['light', 'dark']}
					detectFromSystem
					storageKey="ucum-rust-theme"
				/>
				<TextSizePicker
					label="Text size"
					sizes={['small', 'medium', 'large', 'x-large']}
					storageKey="ucum-rust-text-size"
				/>
				<SharePicker
					label="Share this page"
					url={page.url.href}
					title={page.data.title}
					targets={shareTargets}
					copyLabel="Copy link"
					copiedLabel="Link copied"
					copyFailedLabel="Couldn't copy link"
				/>
			</div>
		</div>
	</div>
</Header>

{@render children()}

<Footer label="Site footer">
	<div class="container">
		<p>
			© {year}
			<a href="https://github.com/ucum-rust">ucum-rust</a>
			· Crate licensed MIT OR Apache-2.0 · Site licensed
			<a href="https://github.com/ucum-rust/ucum-rust/blob/main/ucum-rust.github.io/LICENSE"
				>Apache-2.0</a
			>
			· Built with
			<a href="https://svelte.dev">SvelteKit</a>
			and the
			<a href="https://lilydesignsystem.github.io/">Lily Design System</a>
		</p>
		<p class="notice">
			Unit data: the UCUM table, version {ucumTable.ucumVersion} (revision {ucumTable.revisionDate}),
			reproduced unmodified. {ucumTable.notice}
		</p>
		<p class="notice">
			ucum-rust is an independent implementation. It is not affiliated with, endorsed by, or
			certified by Regenstrief Institute, Inc. or The UCUM Organization.
		</p>
	</div>
</Footer>
