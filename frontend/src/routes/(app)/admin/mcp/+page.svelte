<!--
  Story 32-7 (refs #723) — /admin/mcp : l'écran « Serveur MCP » (Administration).
  Page mince : la logique et l'UI vivent dans `McpServerPanel`.
-->
<script lang="ts">
	import McpServerPanel from '$lib/features/mcp-server/McpServerPanel.svelte';
	import { i18nMsg } from '$lib/shared/utils/i18n.svelte';
</script>

<svelte:head>
	<title>{i18nMsg('mcp-server-title', 'Serveur MCP')} — Kesh</title>
</svelte:head>

<McpServerPanel />
