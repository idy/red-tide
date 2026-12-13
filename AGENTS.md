# Red Tide

Keep combat playable with a handheld controller and entirely offline on Gizlet OS. See README.md for setup and the development commands. Run `./scripts/dev.sh test` before each commit. Verify package and web builds when changing the runtime, content or listing.

Use gizlet/device-input and preserve the user's A/B mapping. Save under GIZLET_SAVE_DIR or the browser player storage API. Follow GIZLET_LANG and support both English and Simplified Chinese. Check layouts on 640×480, 1024×768 and widescreen. Keep static mesh uploads out of the frame loop and profile dense scenes.

Use gizlet/skill's gizlet-dev guide for release checks. The hosted listing is gizlet.io/idy/red-tide. Preserve the app id, package targets and save compatibility. The release operator promotes a checked hosted build. Repository pushes do not switch the Store channel. Keep assets and license notices documented.
