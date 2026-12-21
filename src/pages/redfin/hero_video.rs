use dioxus::prelude::*;

// Generated from assets/apps/redfin/demo.mov by scripts/optimize-images.sh.
const DEMO_VIDEO: &str = "/images/apps/redfin/demo.mp4";
const DEMO_POSTER: &str = "/images/apps/redfin/demo-poster.webp";

#[component]
pub fn HeroVideo() -> Element {
	let mut loaded = use_signal(|| false);

	use_effect(move || {
		spawn(async move {
			let ready = document::eval(
				r#"const v = document.getElementById("redfin-demo"); return !!v && v.readyState >= 3;"#,
			)
			.join::<bool>()
			.await
			.unwrap_or(false);
			if ready {
				loaded.set(true);
			}
		});
	});

	rsx! {
		div { class: "relative aspect-[1920/1276] w-full max-w-2xl overflow-hidden rounded-2xl bg-subtle",
			if !loaded() {
				div { class: "absolute inset-0 animate-pulse bg-subtle" }
			}
			video {
				id: "redfin-demo",
				src: DEMO_VIDEO,
				poster: DEMO_POSTER,
				autoplay: true,
				r#loop: true,
				muted: true,
				playsinline: true,
				oncanplay: move |_| loaded.set(true),
				class: if loaded() { "absolute inset-0 h-full w-full object-cover transition-opacity duration-500 opacity-100" } else { "absolute inset-0 h-full w-full object-cover transition-opacity duration-500 opacity-0" },
			}
		}
	}
}
