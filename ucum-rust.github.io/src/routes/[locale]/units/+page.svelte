<script lang="ts">
	import UnitsPage from '#lib/UnitsPage.svelte';

	let { data } = $props();
</script>

<UnitsPage locale={data.locale} />
