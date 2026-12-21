use dioxus::prelude::*;

const GITHUB_PATH: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";
const LINKEDIN_PATH: &str = "M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433a2.062 2.062 0 0 1-2.063-2.065 2.064 2.064 0 1 1 2.063 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z";
const APPLE_PATH: &str = "M17.05 20.28c-.98.95-2.05.8-3.08.35-1.09-.46-2.09-.48-3.24 0-1.44.62-2.2.44-3.06-.35C2.79 15.25 3.51 7.59 9.05 7.31c1.35.07 2.29.74 3.08.8 1.18-.24 2.31-.93 3.57-.84 1.51.12 2.65.72 3.4 1.8-3.12 1.87-2.38 5.98.48 7.13-.57 1.5-1.31 2.99-2.54 4.09l.01-.01zM12.03 7.25c-.15-2.23 1.66-4.07 3.74-4.25.29 2.58-2.34 4.5-3.74 4.25z";

#[component]
fn Brand(path: &'static str, class: String) -> Element {
	rsx! {
		svg { view_box: "0 0 24 24", class: "fill-current {class}",
			path { d: path }
		}
	}
}

#[component]
pub fn GitHub(class: String) -> Element {
	rsx! {
		Brand { path: GITHUB_PATH, class }
	}
}

#[component]
pub fn LinkedIn(class: String) -> Element {
	rsx! {
		Brand { path: LINKEDIN_PATH, class }
	}
}

#[component]
pub fn Apple(class: String) -> Element {
	rsx! {
		Brand { path: APPLE_PATH, class }
	}
}

#[component]
fn Lucide(class: String, children: Element) -> Element {
	rsx! {
		svg {
			view_box: "0 0 24 24",
			fill: "none",
			stroke: "currentColor",
			stroke_width: "2",
			stroke_linecap: "round",
			stroke_linejoin: "round",
			class,
			{children}
		}
	}
}

#[component]
pub fn Download(class: String) -> Element {
	rsx! {
		Lucide { class,
			path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
			polyline { points: "7 10 12 15 17 10" }
			line {
				x1: "12",
				x2: "12",
				y1: "15",
				y2: "3",
			}
		}
	}
}

#[component]
pub fn Loader(class: String) -> Element {
	rsx! {
		Lucide { class,
			path { d: "M21 12a9 9 0 1 1-6.219-8.56" }
		}
	}
}

#[component]
pub fn Copy(class: String) -> Element {
	rsx! {
		Lucide { class,
			rect {
				width: "14",
				height: "14",
				x: "8",
				y: "8",
				rx: "2",
				ry: "2",
			}
			path { d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" }
		}
	}
}

#[component]
pub fn Check(class: String) -> Element {
	rsx! {
		Lucide { class,
			path { d: "M20 6 9 17l-5-5" }
		}
	}
}

#[component]
pub fn Monitor(class: String) -> Element {
	rsx! {
		Lucide { class,
			rect {
				width: "20",
				height: "14",
				x: "2",
				y: "3",
				rx: "2",
			}
			line {
				x1: "8",
				x2: "16",
				y1: "21",
				y2: "21",
			}
			line {
				x1: "12",
				x2: "12",
				y1: "17",
				y2: "21",
			}
		}
	}
}

#[component]
pub fn Sun(class: String) -> Element {
	rsx! {
		Lucide { class,
			circle { cx: "12", cy: "12", r: "4" }
			path { d: "M12 2v2" }
			path { d: "M12 20v2" }
			path { d: "m4.93 4.93 1.41 1.41" }
			path { d: "m17.66 17.66 1.41 1.41" }
			path { d: "M2 12h2" }
			path { d: "M20 12h2" }
			path { d: "m6.34 17.66-1.41 1.41" }
			path { d: "m19.07 4.93-1.41 1.41" }
		}
	}
}

#[component]
pub fn Moon(class: String) -> Element {
	rsx! {
		Lucide { class,
			path { d: "M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" }
		}
	}
}
