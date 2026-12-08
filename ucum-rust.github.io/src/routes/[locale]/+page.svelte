<script lang="ts">
	import HomePage from '#lib/HomePage.svelte';

	let { data } = $props();
</script>

<HomePage locale={data.locale} rooted={false} />
