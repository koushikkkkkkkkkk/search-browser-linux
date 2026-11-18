// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Sable defaults are deliberately small. They establish the calm, local-first
// browser surface without disabling Firefox security fixes, add-ons, or user
// choice. Users can override every normal preference in about:config.

// Search-style tabs begin in Firefox's native vertical-tabs mode. Firefox owns
// the accessibility, drag/drop, keyboard, and process semantics of the tabs.
pref("sidebar.verticalTabs", true);
pref("sidebar.revamp", true);

// Keep the initial UI quiet. These are recommendation/collection defaults, not
// a substitute for Firefox's security features or the user's chosen extensions.
pref("toolkit.telemetry.enabled", false);
pref("datareporting.healthreport.uploadEnabled", false);
pref("datareporting.policy.dataSubmissionEnabled", false);
pref("browser.discovery.enabled", false);
pref("browser.newtabpage.activity-stream.asrouter.userprefs.cfr.addons", false);
pref("browser.newtabpage.activity-stream.asrouter.userprefs.cfr.features", false);
pref("browser.urlbar.quicksuggest.enabled", false);
pref("browser.urlbar.suggest.quicksuggest.nonsponsored", false);
pref("browser.urlbar.suggest.quicksuggest.sponsored", false);

// Do not start with a promotional new-tab surface. Ctrl+L always opens the
// address field; the user may re-enable Firefox Home in Settings.
pref("browser.newtabpage.enabled", false);
