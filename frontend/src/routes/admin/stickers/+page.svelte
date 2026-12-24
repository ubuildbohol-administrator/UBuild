<script lang="ts">
	import Printer from '@lucide/svelte/icons/printer';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { toast } from '#lib/toast.svelte.ts';

	/** UBuild sticker art, drawn as plain SVG so it prints sharp at any size. Each is a 220×220 die-cut with a white border. */
	const STICKERS: { id: string; name: string; svg: string }[] = [
		{ id: 'logo', name: 'UBuild logo', svg: `<svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="106" fill="#fff"/><circle cx="110" cy="110" r="98" fill="#1f3fae"/><g><rect x="79" y="52" width="18" height="18" rx="4" fill="#f2b632"/><rect x="123" y="52" width="18" height="18" rx="4" fill="#f2b632"/><rect x="79" y="73" width="18" height="18" rx="4" fill="#fff"/><rect x="123" y="73" width="18" height="18" rx="4" fill="#fff"/><rect x="79" y="94" width="18" height="18" rx="4" fill="#fff"/><rect x="123" y="94" width="18" height="18" rx="4" fill="#fff"/><rect x="79" y="115" width="18" height="18" rx="4" fill="#fff"/><rect x="101" y="115" width="18" height="18" rx="4" fill="#fff"/><rect x="123" y="115" width="18" height="18" rx="4" fill="#fff"/></g><text x="110" y="172" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="33" fill="#fff" letter-spacing="3">UBUILD</text></svg>` },
		{ id: 'where', name: 'Where UB builds', svg: `<svg viewBox="0 0 220 220"><rect x="8" y="8" width="204" height="204" rx="44" fill="#fff"/><rect x="16" y="16" width="188" height="188" rx="38" fill="#faf6ec"/><g font-family="Archivo,system-ui,sans-serif" font-weight="800" text-anchor="middle"><text x="110" y="98" font-size="37" fill="#1f3fae">WHERE UB</text><text x="110" y="152" font-size="47" fill="#1f3fae">BUILDS<tspan fill="#f2b632">.</tspan></text></g></svg>` },
		{ id: 'builder', name: 'Student builder', svg: `<svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="106" fill="#fff"/><circle cx="110" cy="110" r="98" fill="#f2b632"/><g fill="#1f3fae"><rect x="104" y="48" width="12" height="16" rx="3"/><path d="M64 104 a46 46 0 0 1 92 0 z"/><rect x="52" y="102" width="116" height="13" rx="6"/></g><g font-family="Archivo,system-ui,sans-serif" font-weight="800" text-anchor="middle" fill="#1f3fae"><text x="110" y="150" font-size="27">STUDENT</text><text x="110" y="178" font-size="27">BUILDER</text></g></svg>` },
		{ id: 'ship', name: 'Ship it', svg: `<svg viewBox="0 0 220 220"><rect x="8" y="8" width="204" height="204" rx="44" fill="#fff"/><rect x="16" y="16" width="188" height="188" rx="38" fill="#1f3fae"/><g><path d="M110 40c20 16 27 44 21 73H89c-6-29 1-57 21-73z" fill="#f2b632"/><circle cx="110" cy="82" r="11" fill="#1f3fae"/><path d="M89 104l-16 15 16 3z" fill="#e0492e"/><path d="M131 104l16 15-16 3z" fill="#e0492e"/><path d="M99 116c4 16 18 16 22 0z" fill="#ff8a3d"/></g><text x="110" y="178" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="40" fill="#fff">SHIP IT</text></svg>` },
		{ id: 'idea', name: 'Bright idea', svg: `<svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="106" fill="#fff"/><circle cx="110" cy="110" r="98" fill="#faf6ec"/><circle cx="110" cy="88" r="34" fill="#f2b632"/><path d="M98 86l12 12 12-12" fill="none" stroke="#1f3fae" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/><rect x="96" y="120" width="28" height="12" rx="3" fill="#1f3fae"/><rect x="99" y="133" width="22" height="8" rx="3" fill="#1f3fae"/><text x="110" y="176" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="26" fill="#1f3fae">BRIGHT IDEA</text></svg>` },
		{ id: 'code', name: 'Built at UB', svg: `<svg viewBox="0 0 220 220"><rect x="8" y="8" width="204" height="204" rx="44" fill="#fff"/><rect x="16" y="16" width="188" height="188" rx="38" fill="#1f3fae"/><text x="110" y="112" text-anchor="middle" font-family="ui-monospace,Consolas,monospace" font-weight="700" font-size="66" fill="#f2b632">&lt;/&gt;</text><text x="110" y="162" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="24" fill="#fff" letter-spacing="0">BUILT AT UB</text></svg>` },
		{ id: 'star', name: 'UBuilder star', svg: `<svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="106" fill="#fff"/><circle cx="110" cy="110" r="98" fill="#faf6ec"/><text x="110" y="126" text-anchor="middle" font-size="96" fill="#f2b632">★</text><text x="110" y="178" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="26" fill="#1f3fae" letter-spacing="1">UBUILDER</text></svg>` },
		{ id: 'bohol', name: 'UB · Bohol', svg: `<svg viewBox="0 0 220 220"><circle cx="110" cy="110" r="106" fill="#fff"/><circle cx="110" cy="110" r="98" fill="#1f3fae"/><circle cx="110" cy="86" r="24" fill="#f2b632"/><g stroke="#f2b632" stroke-width="6" stroke-linecap="round"><line x1="110" y1="52" x2="110" y2="40"/><line x1="110" y1="120" x2="110" y2="132"/><line x1="76" y1="86" x2="64" y2="86"/><line x1="144" y1="86" x2="156" y2="86"/><line x1="134" y1="62" x2="143" y2="53"/><line x1="86" y1="62" x2="77" y2="53"/><line x1="134" y1="110" x2="143" y2="119"/><line x1="86" y1="110" x2="77" y2="119"/></g><text x="110" y="166" text-anchor="middle" font-family="Archivo,system-ui,sans-serif" font-weight="800" font-size="24" fill="#fff" letter-spacing="0">UB · BOHOL</text></svg>` }
	];

	/** Prints the set on its own page, away from the admin chrome, so "Save as PDF" gives a clean A4 sticker sheet. */
	function printSheet() {
		const grid = STICKERS.map((s) => `<figure>${s.svg}</figure>`).join('');
		const sheet = `<!doctype html><html lang="en"><head><meta charset="utf-8" /><title>UBuild stickers</title><style>@page{size:A4;margin:12mm}*{box-sizing:border-box}body{margin:0;font-family:Archivo,system-ui,sans-serif}.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:8mm}figure{margin:0}figure svg{width:100%;height:auto;display:block}</style></head><body><div class="grid">${grid}</div></body></html>`;
		const url = URL.createObjectURL(new Blob([sheet], { type: 'text/html' }));
		const win = window.open(url, '_blank', 'width=820,height=1060');
		if (!win) {
			toast('Allow pop-ups for this page, then try again.', 'error');
			URL.revokeObjectURL(url);
			return;
		}
		win.onload = () => win.print();
		setTimeout(() => URL.revokeObjectURL(url), 60_000);
	}
</script>

<svelte:head><title>Stickers | UBuild</title></svelte:head>
<div class="space-y-5">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1>Stickers</h1>
			<p class="text-muted-foreground mt-1 max-w-prose">A set of UBuild stickers to share with your followers. Print the sheet on sticker paper, or on paper to cut out, and hand them around. In the print dialog, choose <strong class="text-foreground font-semibold">Save as PDF</strong> to keep a copy, and set scale to <strong class="text-foreground font-semibold">100%</strong> for true size.</p>
		</div>
		<Button onclick={printSheet}><Printer class="size-4" aria-hidden="true" />Print / Save as PDF</Button>
	</div>
	<ul class="grid grid-cols-2 gap-4 sm:grid-cols-3 xl:grid-cols-4">
		{#each STICKERS as s (s.id)}
			<li class="panel flex flex-col items-center gap-3 p-4">
				<div class="sticker w-full max-w-36">{@html s.svg}</div>
				<p class="text-muted-foreground text-sm">{s.name}</p>
			</li>
		{/each}
	</ul>
</div>

<style>
	.sticker :global(svg) {
		width: 100%;
		height: auto;
		display: block;
		filter: drop-shadow(0 0.4rem 0.8rem rgb(0 0 0 / 0.35));
	}
</style>
