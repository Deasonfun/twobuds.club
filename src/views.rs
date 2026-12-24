fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn index_page() -> String {
    r##"<!DOCTYPE html>
<html>
	<head>
		<meta charset="utf-8"/>
		<title>[TWO BUDS]</title>
		<link rel="icon" type="image/png" href="/favicon.ico">
		<link rel="stylesheet" href="/css/reset.css"/>
		<link rel="stylesheet" href="/css/style.css"/>
		<script src="/js/htmx.min.js"></script>
	</head>
	<body>
		<header>
			<center>
				<a href="http://twobuds.club"><img id="header-image" src="/two_buds_squiggle.png" alt="Two Buds"/></a>
			</center>
		</header>
		<center>
			<div id="video-container">
				<img
					id="playButton"
					class="play_button"
					src="/play_button.png"
					alt="Play"
					hx-get="/tv/interstitial"
					hx-target="#video-container"
					hx-swap="innerHTML"
				/>
			</div>
			<div id="social-links-container">
				<a href="https://www.youtube.com/channel/UCoJRtvFq6wKvv5YCeocfQIw"><img src="/youtube_logo.png" class="social-links" alt="YouTube"/></a>
				<a href="https://twitter.com/twobuds_?s=20"><img src="/twitter_logo.png" class="social-links" alt="Twitter"/></a>
				<a href="https://discord.com/invite/uU8RWNh"><img src="/discord_logo.png" class="social-links" alt="Discord"/></a>
				<a href="https://github.com/Deasonfun/twobuds.club"><img src="/github_logo.png" class="social-links" alt="GitHub"/></a>
			</div>
		</center>
	</body>
</html>
"##.to_string()
}

pub fn interstitial_fragment() -> String {
    r##"<video
	src="/content/video/support/snow2.mp4"
	class="interstitial"
	autoplay
	loop
	playsinline
	hx-get="/tv/next"
	hx-trigger="load delay:750ms"
	hx-target="#video-container"
	hx-swap="innerHTML"
></video>"##
        .to_string()
}

pub fn clip_fragment(clip_url: &str, duration_secs: u32) -> String {
    let escaped_url = escape_html(clip_url);
    format!(
        r##"<div
	id="video-wrapper"
	style="display: inline-block; position: relative;"
	onmouseenter="var v = document.getElementById('main_video'); if (v) v.controls = true;"
>
	<video
		id="main_video"
		class="screen"
		src="{escaped_url}"
		autoplay
		playsinline
		hx-get="/tv/interstitial"
		hx-trigger="ended, clip-timeout"
		hx-target="#video-container"
		hx-swap="innerHTML"
		onloadedmetadata="if (this.duration && isFinite(this.duration)) {{ this.currentTime = Math.floor(Math.random() * (Math.floor(this.duration) + 1)); }}"
	></video>
	<div
		id="video-click-overlay"
		hx-get="/tv/next"
		hx-target="#video-container"
		hx-swap="innerHTML"
		title="Click for next video"
		style="position: absolute; top: 0; left: 0; right: 0; bottom: 48px; z-index: 2; cursor: url('/cursor2.ico'), pointer;"
	></div>
</div>
<script>
	(function () {{
		var video = document.getElementById('main_video');
		if (!video) return;
		var elapsed = 0;
		var limit = {duration_secs};
		function checkTime() {{
			if (!document.body.contains(video)) return;
			if (elapsed >= limit) {{
				htmx.trigger(video, 'clip-timeout');
				return;
			}}
			if (!video.paused) {{
				elapsed++;
			}}
			setTimeout(checkTime, 2000);
		}}
		setTimeout(checkTime, 2000);
	}})();
</script>"##
    )
}

pub fn empty_clips_fragment() -> String {
    r##"<p style="font-family: 'SugarpunchDEMO', sans-serif; padding: 2em;">No clips found.</p>"##
        .to_string()
}

pub fn cubetime_page() -> String {
    r##"<!DOCTYPE html>
<html>
	<head>
		<meta charset="utf-8"/>
		<title>[TWO BUDS] - CUBETIME</title>
		<link rel="stylesheet" href="/css/style.css"/>
		<script src="/js/htmx.min.js"></script>
		<style>
			body,
			html {
				overflow: hidden;
				margin: 0;
				padding: 0;
				height: 100%;
			}
			#background-img {
				position: absolute;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: -1;
				opacity: 100%;
				transition: opacity 2s ease-in-out, width 2s ease-in-out;
			}
			#background-img.fade {
				opacity: 0;
				width: 80%;
			}
			#cube_vid {
				position: absolute;
				width: 100%;
				height: 100%;
				object-fit: cover;
				z-index: -1;
				opacity: 0%;
				transition: opacity 2s ease-in-out;
			}
			#cube_vid.fade {
				opacity: 1;
			}
			#logo-button {
				position: absolute;
				width: 90%;
				height: auto;
				object-fit: cover;
				overflow: hidden;
				top: 50%;
				left: 50%;
				transform: translate(-50%, -50%);
				transition: opacity 2s ease-in-out, width 2s ease-in-out;
			}
			#logo-button.fade {
				opacity: 0;
				width: 80%;
			}
			#logo-button:hover {
				filter: invert(1);
			}
		</style>
	</head>
	<body>
		<img id="background-img" src="/cubetime/reborn_hallway.png" alt=""/>
		<img
			id="logo-button"
			src="/cubetime/tb_logo.png"
			alt="Enter Cubetime"
			hx-get="/cubetime/play"
			hx-target="#cubetime-media"
			hx-swap="innerHTML"
			hx-trigger="click once"
			hx-on::after-request="document.getElementById('logo-button').classList.add('fade'); document.getElementById('background-img').classList.add('fade');"
		/>
		<div id="cubetime-media"></div>
	</body>
</html>
"##
    .to_string()
}

pub fn cubetime_media_fragment() -> String {
    r##"<video id="cube_vid" loop autoplay playsinline width="300">
	<source src="/cubetime/cube.mp4" type="video/mp4">
</video>
<audio id="cube_mus" loop autoplay>
	<source src="/cubetime/cube_mus.mp3" type="audio/mp3">
</audio>
<audio id="cube_button" autoplay>
	<source src="/cubetime/cube-button-sound.mp3" type="audio/mp3">
</audio>
<script>
	(function () {
		var vid = document.getElementById('cube_vid');
		var mus = document.getElementById('cube_mus');
		var btn = document.getElementById('cube_button');
		if (vid) {
			vid.play().catch(function () {});
			requestAnimationFrame(function () {
				vid.classList.add('fade');
			});
		}
		if (mus) mus.play().catch(function () {});
		if (btn) btn.play().catch(function () {});
	})();
</script>"##
        .to_string()
}
