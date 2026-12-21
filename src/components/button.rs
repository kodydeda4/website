const BASE: &str = "inline-flex shrink-0 items-center justify-center gap-1.5 border border-transparent bg-clip-padding font-medium whitespace-nowrap transition-all outline-none select-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 active:scale-98 disabled:pointer-events-none disabled:opacity-50";

const LARGE_PILL: &str = "h-11 w-full rounded-full px-6 text-base";

/// Expo's primary button: solid black (white in dark mode), softening to gray-12 on hover.
pub fn primary_lg() -> String {
	format!("{BASE} {LARGE_PILL} bg-primary text-primary-foreground hover:bg-primary-hover")
}

/// Borderless subtle fill, element fill on hover (Expo's card colours).
pub fn secondary_lg() -> String {
	format!("{BASE} {LARGE_PILL} bg-subtle text-foreground hover:bg-muted")
}

pub fn ghost(extra: &str) -> String {
	format!("{BASE} text-sm hover:bg-muted hover:text-foreground {extra}")
}
