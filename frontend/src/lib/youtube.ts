/** The video id of a watch, youtu.be, Shorts, embed or live link; null when it is not one. Mirrors the API's rule. */
export function youtubeId(value: string): string | null {
	let url: URL;
	try {
		url = new URL(value.trim());
	} catch {
		return null;
	}
	if (!/^https?:$/.test(url.protocol)) return null;
	const [, first, second] = url.pathname.split('/');
	const host = url.hostname.replace(/^www\./, '');
	let id: string | null | undefined;
	if (host === 'youtu.be') id = first;
	else if (['youtube.com', 'm.youtube.com', 'music.youtube.com', 'youtube-nocookie.com'].includes(host)) {
		id = first === 'watch' ? url.searchParams.get('v') : ['shorts', 'embed', 'live'].includes(first ?? '') ? second : null;
	}
	return id && /^[\w-]{11}$/.test(id) ? id : null;
}
