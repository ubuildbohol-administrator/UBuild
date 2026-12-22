<script lang="ts">
	import { BADGES } from '#lib/components/Badges.svelte';
</script>

<svelte:head><title>Voting and leaderboard rules | UBuild</title><meta name="description" content="How votes, weekly rankings and reviews work on UBuild." /></svelte:head>
<div class="wrap py-8">
	<div class="prose max-w-2xl">
		<h1>Voting and leaderboard rules</h1>
		<h2>Votes</h2>
		<ul>
			<li>Every verified student or alumnus has one vote per project, and can take it back at any time.</li>
			<li>You cannot vote for a project you own or are part of. If you join a project later, your vote for it is withdrawn.</li>
			<li>Your vote belongs to the week you first gave it. Taking it back and voting again returns it to that same week, never to a newer one.</li>
			<li>Votes from suspended accounts do not count.</li>
		</ul>
		<h2>Rankings</h2>
		<ul>
			<li>A week runs from Monday 12:00 midnight to the next Monday 12:00 midnight, Philippine time.</li>
			<li>The weekly and monthly rankings count only votes given in that period. A project also shows all the votes it ever received.</li>
			<li>Only published projects whose owner is verified and not suspended are ranked.</li>
			<li>With equal votes, the project that reached its total first ranks higher, then the one published first.</li>
			<li>When a week closes, its results are saved and do not change afterwards. You can find them under <a href="/leaderboard/archive">past winners</a>.</li>
		</ul>
		<h2>Stars and reviews</h2>
		<ul>
			<li>Every verified member can give a project one to five stars, once, and change or remove them later. Writing a review is optional.</li>
			<li>You cannot rate a project you own or are part of.</li>
			<li>Stars and reviews from suspended accounts do not count.</li>
			<li>Stars and votes are separate. Votes decide the weekly, monthly and all time rankings. Stars decide Top rated.</li>
			<li>Top rated looks at the average and at how many people rated. Every project is counted as if it began with five 3-star ratings, so many good ratings rank above one perfect score.</li>
		</ul>
		<h2 id="badges">Badges</h2>
		<ul>
			{#each Object.entries(BADGES) as [key, { label, about }] (key)}<li><strong>{label}.</strong> {about}</li>{/each}
			<li>Badges update by themselves and show only on public profiles of verified members. Votes stay private, so they never earn a badge.</li>
		</ul>
		<h2>Fair play</h2>
		<p>Using several accounts, trading votes or paying for them leads to suspension. If you notice something odd, use the report button on the project.</p>
	</div>
</div>
