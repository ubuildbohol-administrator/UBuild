import backArt from './assets/member-id-back-print.webp';
import frontArt from './assets/member-id-front-print.webp';

/** Turns the card on the screen into a PDF for printing, so both always look the same. Drawn at 600 dpi. */
const MM = { width: 85.6, height: 53.98 };
/** The card is laid out ten pixels to a millimetre. */
const PX = 10;
const DOTS = 600 / 25.4 / PX;

async function picture(src: string) {
	const image = new Image();
	// Asked for again under another address: the copy on the page was loaded without permission to be drawn.
	if (/^https?:/.test(src)) {
		image.crossOrigin = 'anonymous';
		src += `${src.includes('?') ? '&' : '?'}print`;
	}
	image.src = src;
	await image.decode();
	return image;
}

/** An icon as a picture. Colours from the page's style sheet are written into it. */
function drawing(svg: SVGElement, width: number, height: number) {
	const style = getComputedStyle(svg);
	const copy = svg.cloneNode(true) as SVGElement;
	copy.setAttribute('width', String(width * DOTS));
	copy.setAttribute('height', String(height * DOTS));
	const text = new XMLSerializer()
		.serializeToString(copy)
		.replace(/var\((--[\w-]+)\)/g, (_, name: string) => style.getPropertyValue(name).trim())
		.replaceAll('currentColor', style.color);
	return picture(`data:image/svg+xml,${encodeURIComponent(text)}`);
}

/** Every line of text in an element with its place, found by asking the browser where each letter is. */
function* lines(node: Text) {
	const range = document.createRange();
	let line: { text: string; left: number; right: number; top: number } | undefined;
	for (let i = 0; i < node.data.length; i++) {
		range.setStart(node, i);
		range.setEnd(node, i + 1);
		const box = range.getClientRects()[0];
		if (!box?.width) continue;
		if (line && Math.abs(line.top - box.top) > 2) {
			yield line;
			line = undefined;
		}
		line ??= { text: '', left: box.left, right: box.right, top: box.top };
		line.text += node.data[i];
		if (node.data[i] !== ' ') line.right = box.right;
	}
	if (line) yield line;
}

async function paint(face: HTMLElement, art: string, bleed: number) {
	const canvas = document.createElement('canvas');
	canvas.width = Math.round((MM.width + 2 * bleed) * PX * DOTS);
	canvas.height = Math.round((MM.height + 2 * bleed) * PX * DOTS);
	const pen = canvas.getContext('2d')!;
	const ground = await picture(art);
	const cover = Math.max(canvas.width / ground.width, canvas.height / ground.height);
	pen.drawImage(ground, (canvas.width - ground.width * cover) / 2, (canvas.height - ground.height * cover) / 2, ground.width * cover, ground.height * cover);

	const origin = face.getBoundingClientRect();
	pen.setTransform(DOTS, 0, 0, DOTS, (bleed * PX - origin.left) * DOTS, (bleed * PX - origin.top) * DOTS);
	for (const item of face.querySelectorAll<HTMLElement | SVGElement>('*')) {
		const box = item.getBoundingClientRect();
		const style = getComputedStyle(item);
		if (item instanceof SVGSVGElement) pen.drawImage(await drawing(item, box.width, box.height), box.left, box.top, box.width, box.height);
		if (!(item instanceof HTMLElement) || item.classList.contains('sheen')) continue;
		const shape = () => {
			pen.beginPath();
			pen.roundRect(box.left, box.top, box.width, box.height, Math.min(parseFloat(style.borderTopLeftRadius) || 0, box.width / 2, box.height / 2));
		};
		if (!/^(transparent|rgba\(0, 0, 0, 0\))$/.test(style.backgroundColor)) {
			shape();
			pen.fillStyle = style.backgroundColor;
			pen.fill();
		}
		if (item instanceof HTMLImageElement) {
			const image = await picture(item.src);
			const side = Math.min(image.width, image.height);
			pen.save();
			shape();
			pen.clip();
			pen.drawImage(image, (image.width - side) / 2, (image.height - side) / 2, side, side, box.left, box.top, box.width, box.height);
			pen.restore();
		}
		for (const node of item.childNodes) {
			if (!(node instanceof Text) || !node.data.trim()) continue;
			pen.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
			pen.fillStyle = style.color;
			for (const line of lines(node)) {
				if (line.top > box.bottom - 2) break; // cut off on the screen as well
				const text = line.text.trimEnd();
				pen.letterSpacing = '0px';
				const measured = pen.measureText(text);
				pen.letterSpacing = `${(line.right - line.left - measured.width) / text.length}px`;
				pen.fillText(text, line.left, line.top + measured.fontBoundingBoxAscent);
			}
		}
	}
	return pen.getImageData(0, 0, canvas.width, canvas.height);
}

/** Without loss, so small letters and the QR code stay sharp. */
async function squeeze({ data }: ImageData) {
	const rgb = new Uint8Array((data.length / 4) * 3);
	for (let from = 0, to = 0; from < data.length; from += 4) {
		rgb[to++] = data[from]!;
		rgb[to++] = data[from + 1]!;
		rgb[to++] = data[from + 2]!;
	}
	return new Uint8Array(await new Response(new Blob([rgb]).stream().pipeThrough(new CompressionStream('deflate'))).arrayBuffer());
}

/** A PDF with one picture filling each page. `bleed` is the extra art around the cut line, in millimetres. */
async function pdf(pages: ImageData[], bleed: number) {
	const point = (mm: number) => ((mm * 72) / 25.4).toFixed(3);
	const [width, height] = [point(MM.width + 2 * bleed), point(MM.height + 2 * bleed)];
	const trim = [bleed, bleed, bleed + MM.width, bleed + MM.height].map(point).join(' ');
	const objects: (string | [string, Uint8Array<ArrayBuffer>])[] = ['<</Type/Catalog/Pages 2 0 R>>', `<</Type/Pages/Count ${pages.length}/Kids[${pages.map((_, i) => `${3 + i * 3} 0 R`).join(' ')}]>>`];
	for (const [i, page] of pages.entries()) {
		const id = 3 + i * 3;
		const place = `${width} 0 0 ${height} 0 0 cm /Card Do`;
		const bytes = await squeeze(page);
		objects.push(
			`<</Type/Page/Parent 2 0 R/MediaBox[0 0 ${width} ${height}]/BleedBox[0 0 ${width} ${height}]/TrimBox[${trim}]/Contents ${id + 1} 0 R/Resources<</XObject<</Card ${id + 2} 0 R>>>>>>`,
			`<</Length ${place.length}>>\nstream\n${place}\nendstream`,
			[`<</Type/XObject/Subtype/Image/Width ${page.width}/Height ${page.height}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/FlateDecode/Length ${bytes.length}>>\nstream\n`, bytes]
		);
	}
	const parts: BlobPart[] = [];
	let length = 0;
	const add = (part: string | Uint8Array<ArrayBuffer>) => {
		parts.push(part);
		length += part.length; // everything written as text here is plain ASCII
	};
	add('%PDF-1.4\n');
	const places = objects.map((object, i) => {
		const at = length;
		add(`${i + 1} 0 obj\n`);
		if (typeof object === 'string') add(object);
		else {
			add(object[0]);
			add(object[1]);
			add('\nendstream');
		}
		add('\nendobj\n');
		return at;
	});
	const table = length;
	add(`xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${places.map((at) => `${String(at).padStart(10, '0')} 00000 n \n`).join('')}trailer\n<</Size ${objects.length + 1}/Root 1 0 R>>\nstartxref\n${table}\n%%EOF`);
	return new Blob(parts, { type: 'application/pdf' });
}

/** Saves the front and back of the card inside `scene` as a two-page PDF. */
export async function savePdf(scene: HTMLElement, name: string, bleed: number) {
	await document.fonts.ready;
	// A flat copy at a fixed size, out of sight: the one on the page is tilted, turned and as wide as the screen.
	const stage = document.createElement('div');
	stage.style.cssText = `position:fixed;top:0;left:-9999px;width:${MM.width * PX}px;height:${MM.height * PX}px;container-type:inline-size`;
	const faces = [...scene.querySelectorAll<HTMLElement>('.face')].map((face) => face.cloneNode(true) as HTMLElement);
	for (const face of faces) face.style.transform = 'none';
	stage.append(...faces);
	document.body.append(stage);
	try {
		const pages: ImageData[] = [];
		for (const [i, face] of faces.entries()) pages.push(await paint(face, i ? backArt : frontArt, bleed));
		const link = document.createElement('a');
		link.href = URL.createObjectURL(await pdf(pages, bleed));
		link.download = `${name}.pdf`;
		link.click();
		setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
	} finally {
		stage.remove();
	}
}
