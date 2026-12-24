/**
 * The page a visitor sees while the site is in maintenance mode. It is one self-contained HTML document with its own
 * styles and no outside assets, so it still renders even when nothing else is being served, and it is returned with a
 * 503 so crawlers know to come back. Staff never see it — the request handler lets them through to turn the mode off.
 */
export const DOWN_PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<meta name="robots" content="noindex" />
<title>Under maintenance · UBuild</title>
<style>
  :root { color-scheme: dark; }
  * { box-sizing: border-box; }
  html, body { height: 100%; margin: 0; }
  body {
    display: grid;
    place-items: center;
    padding: 2rem;
    font-family: "Archivo", system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
    color: #e7ebf4;
    background:
      radial-gradient(60% 55% at 50% 30%, rgba(31, 63, 174, 0.35), transparent 70%),
      radial-gradient(90% 80% at 50% 120%, rgba(242, 182, 50, 0.12), transparent 60%),
      #070b16;
  }
  main {
    width: min(34rem, 100%);
    text-align: center;
  }
  .mark {
    width: 5.5rem;
    height: 5.5rem;
    margin: 0 auto 1.75rem;
    filter: drop-shadow(0 1rem 2.5rem rgba(31, 63, 174, 0.6));
  }
  .mark svg { width: 100%; height: 100%; display: block; }
  h1 {
    margin: 0 0 0.75rem;
    font-size: clamp(1.75rem, 6vw, 2.75rem);
    font-weight: 800;
    letter-spacing: -0.02em;
    line-height: 1.05;
  }
  p {
    margin: 0 auto;
    max-width: 28rem;
    font-size: 1.0625rem;
    line-height: 1.6;
    color: #aeb8d0;
  }
  .dots {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
    margin: 2.25rem 0 0;
  }
  .dots span {
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 999px;
    background: #f2b632;
    opacity: 0.35;
    animation: pulse 1.4s ease-in-out infinite;
  }
  .dots span:nth-child(2) { animation-delay: 0.2s; }
  .dots span:nth-child(3) { animation-delay: 0.4s; }
  .foot {
    margin-top: 2.75rem;
    font-size: 0.8125rem;
    letter-spacing: 0.01em;
    color: #6b7693;
  }
  @keyframes pulse {
    0%, 100% { opacity: 0.3; transform: translateY(0); }
    50% { opacity: 1; transform: translateY(-0.2rem); }
  }
  @media (prefers-reduced-motion: reduce) {
    .dots span { animation: none; opacity: 0.7; }
  }
</style>
</head>
<body>
<main>
  <div class="mark" aria-hidden="true">
    <svg viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
      <rect width="64" height="64" rx="16" fill="#1f3fae" />
      <g>
        <rect x="17" y="13" width="9" height="9" rx="2.5" fill="#f2b632" />
        <rect x="38" y="13" width="9" height="9" rx="2.5" fill="#f2b632" />
        <rect x="17" y="23" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="38" y="23" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="17" y="33" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="38" y="33" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="17" y="43" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="27.5" y="43" width="9" height="9" rx="2.5" fill="#ffffff" />
        <rect x="38" y="43" width="9" height="9" rx="2.5" fill="#ffffff" />
      </g>
    </svg>
  </div>
  <h1>We&rsquo;ll be right back</h1>
  <p>UBuild is taking a short break for a tune-up. Please check again in a little while &mdash; it won&rsquo;t be long.</p>
  <div class="dots" aria-hidden="true"><span></span><span></span><span></span></div>
  <p class="foot">University of Bohol &middot; UBuild</p>
</main>
</body>
</html>`;
