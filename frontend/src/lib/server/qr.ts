import type { RequestEvent } from '@sveltejs/kit';
import { encode } from 'uqr';

/** The QR code of a virtual ID, as an SVG picture with the white border that scanners need. */
export function cardQr(event: RequestEvent, code: string) {
	const { data, size } = encode(`${event.url.origin}/id/${code}`, { ecc: 'M', border: 4 });
	const path = data.flatMap((row, y) => row.map((dark, x) => (dark ? `M${x} ${y}h1v1h-1z` : ''))).join('');
	return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="1000" viewBox="0 0 ${size} ${size}" shape-rendering="crispEdges"><path fill="#fff" d="M0 0h${size}v${size}H0z"/><path d="${path}"/></svg>`)}`;
}
