// Cheip OS: Firefox on a phone with 738 MB of RAM (Lumia 735).
// Loaded after mobile-config-firefox (mobile UI, touch, zoom).
// Fewer processes: one content process, no site isolation
pref("fission.autostart", false);
pref("dom.ipc.processCount", 1);
pref("dom.ipc.processCount.webIsolated", 1);
pref("dom.ipc.processPrelaunch.enabled", false);
pref("browser.preferences.defaultPerformanceSettings.enabled", false);
// Less memory held for pages and history
pref("browser.sessionhistory.max_total_viewers", 0);
pref("browser.cache.memory.capacity", 16384);
pref("browser.sessionstore.max_tabs_undo", 2);
pref("browser.tabs.unloadOnLowMemory", true);
pref("image.mem.max_decoded_image_kb", 32768);
// No background work on a phone
pref("browser.startup.preXulSkeletonUI", false);
pref("app.update.enabled", false);
pref("toolkit.telemetry.enabled", false);
pref("datareporting.healthreport.uploadEnabled", false);
pref("extensions.pocket.enabled", false);
pref("browser.newtabpage.activity-stream.feeds.topsites", false);
pref("browser.newtabpage.activity-stream.feeds.section.topstories", false);
// Touch: pan with a finger, pinch to zoom
pref("dom.w3c_touch_events.enabled", 1);
pref("apz.allow_zooming", true);
pref("apz.allow_double_tap_zooming", true);
pref("browser.gesture.pinch.in", "");
pref("browser.gesture.pinch.out", "");
