<script lang="ts">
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
	import { ucumTable, kinds, type Unit } from '#lib/units.js';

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
	<meta
		name="description"
		content="Browse all UCUM unit atoms and prefixes: codes, names, properties, definitions, and canonical forms, as computed by the ucum-rust crate."
	/>
</svelte:head>

<main id="content">
	<section aria-labelledby="units-heading">
		<div class="container">
			<h1 id="units-heading">UCUM units</h1>
			<p>
				Every unit atom in UCUM {ucumTable.ucumVersion} (revision {ucumTable.revisionDate}), as the
				<code>ucum-rust</code> crate reads them. Codes are case-sensitive; prefix a <em>metric</em> unit
				to scale it (<code>mg</code>, <code>kPa</code>, <code>uL</code>). The canonical column is
				computed by the crate: one of the unit, in UCUM's base units.
			</p>

			<div class="controls">
				<SearchInput
					label="Search units by code, name, symbol, or property"
					placeholder="Search: inch, mm[Hg], pressure…"
					bind:value={query}
				/>
				<Select label="Filter by kind" bind:value={kind}>
					<Option value="all">All kinds</Option>
					{#each kinds as k (k)}
						<Option value={k}>{k}</Option>
					{/each}
				</Select>
				<Select label="Filter by property" bind:value={property}>
					<Option value="all">All properties</Option>
					{#each properties as p (p)}
						<Option value={p}>{p}</Option>
					{/each}
				</Select>
				<p class="count" aria-live="polite">
					Showing {filtered.length} of {ucumTable.units.length}
				</p>
			</div>

			<div class="table-scroll">
				<DataTable label="UCUM unit atoms">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Code</DataTableTH>
							<DataTableTH scope="col">Name</DataTableTH>
							<DataTableTH scope="col">Property</DataTableTH>
							<DataTableTH scope="col">Kind</DataTableTH>
							<DataTableTH scope="col">Metric</DataTableTH>
							<DataTableTH scope="col">Definition</DataTableTH>
							<DataTableTH scope="col">Canonical</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each filtered as unit (unit.code)}
							<DataTableRow>
								<DataTableTD><code>{unit.code}</code></DataTableTD>
								<DataTableTD>
									{unit.names.join('; ')}
									{#if unit.printSymbol && unit.printSymbol !== unit.code}
										<span class="muted">({unit.printSymbol})</span>
									{/if}
								</DataTableTD>
								<DataTableTD>{unit.property}</DataTableTD>
								<DataTableTD><span class="kind" data-kind={unit.kind}>{unit.kind}</span></DataTableTD>
								<DataTableTD>{unit.isMetric ? 'yes' : 'no'}</DataTableTD>
								<DataTableTD>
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
				<p class="muted">No unit matches. Try a name such as “liter” or a property such as “mass”.</p>
			{/if}
		</div>
	</section>

	<section aria-labelledby="prefixes-heading">
		<div class="container">
			<h2 id="prefixes-heading">Prefixes</h2>
			<p>Prefixes apply only to metric units. The exponent applies to both: <code>cm3</code> is 10<sup>−6</sup> m³.</p>
			<div class="table-scroll">
				<DataTable label="UCUM prefixes">
					<DataTableHead>
						<DataTableRow>
							<DataTableTH scope="col">Code</DataTableTH>
							<DataTableTH scope="col">Case-insensitive</DataTableTH>
							<DataTableTH scope="col">Name</DataTableTH>
							<DataTableTH scope="col">Symbol</DataTableTH>
							<DataTableTH scope="col">Value</DataTableTH>
						</DataTableRow>
					</DataTableHead>
					<DataTableBody>
						{#each ucumTable.prefixes as prefix (prefix.code)}
							<DataTableRow>
								<DataTableTD><code>{prefix.code}</code></DataTableTD>
								<DataTableTD><code>{prefix.codeCi}</code></DataTableTD>
								<DataTableTD>{prefix.name}</DataTableTD>
								<DataTableTD>{prefix.printSymbol}</DataTableTD>
								<DataTableTD class="number"><code>{prefix.value}</code></DataTableTD>
							</DataTableRow>
						{/each}
					</DataTableBody>
				</DataTable>
			</div>
		</div>
	</section>

	<section aria-labelledby="units-license-heading">
		<div class="container">
			<h2 id="units-license-heading">About this data</h2>
			<Alert type="info" heading="Reproduced from the UCUM table">
				<p>{ucumTable.notice}</p>
				<p>
					Special units are on non-ratio scales and have no canonical multiple; arbitrary units are
					dimensions of their own. See the crate's
					<a href="https://github.com/ucum-rust/ucum-rust/tree/main/spec">spec</a> for how each is
					treated.
				</p>
			</Alert>
		</div>
	</section>
</main>
