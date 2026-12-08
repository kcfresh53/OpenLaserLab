/** macOS has its own menu bar at the top of the screen; other systems use the in-app toolbar. */
export const IS_MAC: boolean = typeof navigator !== "undefined" && navigator.userAgent.includes("Mac");
