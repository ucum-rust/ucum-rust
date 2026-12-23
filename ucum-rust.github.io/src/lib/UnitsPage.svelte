<script lang="ts">
	// The unit browser, for any locale. Unit names, properties, and
	// definitions are UCUM data and stay as the table gives them (English).
	import {
		SearchInput,
		Select,
		Option,
		Alert,
		DataTable,
		DataTableHead,
		DataTableBody,
		DataTableRow,
		DataTableTH,
		DataTableTD
	} from '@lilydesignsystem/svelte-headless';
	import { ucumTable, kinds, type Kind, type Unit } from '#lib/units.js';
	import { ui, fmt, type Strings } from '#lib/i18n.js';
	import type { Locale } from '#lib/locales.js';
	import { scrollable } from '#lib/scrollable.js';
	import { jsonLdScript, unitsJsonLd } from '#lib/schema.js';

	let { locale, rooted = false }: { locale: Locale; rooted?: boolean } = $props();

	const t = $derived(ui(locale));
	const versions = { version: ucumTable.ucumVersion, date: ucumTable.revisionDate };

	const KIND_KEYS: Record<Kind, keyof Strings> = {
		base: 'kindBase',
		derived: 'kindDerived',
		special: 'kindSpecial',
		arbitrary: 'kindArbitrary'
	};
	const kindLabel = (kind: Kind): string => t[KIND_KEYS[kind]];

	let query = $state('');
	let kind = $state('all');

	const properties = [...new Set(ucumTable.units.map((unit) => unit.property))].sort((a, b) =>
		a.localeCompare(b)
	);
	let property = $state('all');

	/** Case-insensitive match against code, c/i code, names, symbol, property. */
	const matches = (unit: Unit, needle: string): boolean =>
		[unit.code, unit.codeCi, unit.property, unit.printSymbol ?? '', ...unit.names].some((text) =>
			text.toLowerCase().includes(needle)
		);

	const filtered = $derived.by(() => {
		const needle = query.trim().toLowerCase();
		return ucumTable.units.filter(
			(unit) =>
				(kind === 'all' || unit.kind === kind) &&
				(property === 'all' || unit.property === property) &&
				(needle === '' || matches(unit, needle))
		);
	});

	const canonical = (unit: Unit): string =>
		unit.canonicalUnit === null ? '' : `${unit.canonicalMagnitude} ${unit.canonicalUnit}`;
</script>

<svelte:head>
	<meta name="description" content={t.metaUnits} />
	{@html jsonLdScript(unitsJsonLd({ locale, rooted, title: t.unitsTitle, description: t.metaUnits }))}
</svelte:head>

<main id="content">
	<section aria-labelledby="units-heading">
		<div class="container">
			<h1 id="units-heading">{t.unitsHeading}</h1>
			<p>{@html fmt(t.unitsIntroHtml, versions)}</p>

			<div class="controls">
				<SearchInput label={t.searchLabel} placeholder={t.searchPlaceholder} bind:value={query} />
				<Select label={t.filterKind} bind:value={kind}>
					<Option value="all">{t.allKinds}</Option>
					{#each kinds as k (k)}
						<Option value={k}>{kindLabel(k)}</Option>
					{/each}
				</Select>
				<Select label={t.filterProperty} bind:value={property}>
					<Option value="all">{t.allProperties}</Option>
					{#each properties as p (p)}
						<Option value={p} lang="en">{p}</Option>
					{/each}
				</Select>
				<p class="count" aria-live="polite">
					{fmt(t.showing, { n: filtered.length, total: ucumTable.units.length })}
				</p>
			</div>

			<div class="table-scroll" {@attach scrollable(t.unitsTableLabel)}>
				<DataTable label={t.unitsTableLabel}>
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">{t.colCode}</DataTableTH>
							<DataTableTH scope="col">{t.colName}</DataTableTH>
							<DataTableTH scope="col">{t.colProperty}</DataTableTH>
							<DataTableTH scope="col">{t.colKind}</DataTableTH>
							<DataTableTH scope="col">{t.colMetric}</DataTableTH>
							<DataTableTH scope="col">{t.colDefinition}</DataTableTH>
							<DataTableTH scope="col">{t.colCanonicalShort}</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each filtered as unit (unit.code)}
							<DataTableRow>
								<DataTableTD><code>{unit.code}</code></DataTableTD>
								<DataTableTD>
									<span lang="en">{unit.names.join('; ')}</span>
									{#if unit.printSymbol && unit.printSymbol !== unit.code}
										<span class="muted"><bdi dir="ltr" lang="en">({unit.printSymbol})</bdi></span>
									{/if}
								</DataTableTD>
								<DataTableTD><span lang="en">{unit.property}</span></DataTableTD>
								<DataTableTD
									><span class="kind" data-kind={unit.kind}>{kindLabel(unit.kind)}</span></DataTableTD
								>
								<DataTableTD>{unit.isMetric ? t.yes : t.no}</DataTableTD>
								<DataTableTD class="definition">
									{#if unit.definition}<code>{unit.definition}</code>{/if}
								</DataTableTD>
								<DataTableTD>
									{#if unit.canonicalUnit !== null}<code>{canonical(unit)}</code>{/if}
								</DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
			{#if filtered.length === 0}
				<p class="muted">{t.noMatch}</p>
			{/if}
		</div>
	</section>

	<section aria-labelledby="prefixes-heading">
		<div class="container">
			<h2 id="prefixes-heading">{t.prefixesHeading}</h2>
			<p>{@html t.prefixesIntroHtml}</p>
			<div class="table-scroll" {@attach scrollable(t.prefixesLabel)}>
				<DataTable label={t.prefixesLabel}>
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">{t.colCode}</DataTableTH>
							<DataTableTH scope="col">{t.colCaseInsensitive}</DataTableTH>
							<DataTableTH scope="col">{t.colName}</DataTableTH>
							<DataTableTH scope="col">{t.colSymbol}</DataTableTH>
							<DataTableTH scope="col">{t.colValue}</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each ucumTable.prefixes as p (p.code)}
							<DataTableRow>
								<DataTableTD><code>{p.code}</code></DataTableTD>
								<DataTableTD><code>{p.codeCi}</code></DataTableTD>
								<DataTableTD><span lang="en">{p.name}</span></DataTableTD>
								<DataTableTD><bdi dir="ltr" lang="en">{p.printSymbol}</bdi></DataTableTD>
								<DataTableTD class="number"><code>{p.value}</code></DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="units-license-heading">
		<div class="container">
			<h2 id="units-license-heading">{t.aboutHeading}</h2>
			<Alert type="info" heading={t.aboutAlertHeading}>
				<p lang="en">{ucumTable.notice}</p>
				<p>{@html t.aboutBodyHtml}</p>
			</Alert>
		</div>
	</section>
</main>
