<h1 align="center">Ftrack Studio - Production Tracking and Review Platform for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Ftrack Studio - shot tracking, review sessions, asset management, production scheduling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ftrack Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Run the Setup</h2>

<p align="center">
  <a href="https://joaquinkilic.github.io/ftrack-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ftrack Studio

Ftrack Studio is a production tracking and review platform by Ftrack, built for VFX and animation studios. It combines shot and asset tracking, review sessions, scheduling, and reporting in a Windows desktop client tied to a studio server.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | Six-core 3.0 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 3.3 capable | Dedicated GPU with 4 GB VRAM |
| Storage | 500 MB for client | SSD with 2 GB free for cache |
| Network | 10 Mbps to studio server | Wired 100 Mbps or faster |

## Recipes

### Recipe 1: Create a shot and link it to a sequence

Set up a new shot under an existing sequence so tracking and versions attach correctly.
​
1. Open the project in the Projects panel and expand the Sequences folder.
2. Right-click the target sequence and choose Create Object, then Shot.
3. Name the shot in the Create dialog and set frame range and handles.
4. Click Create, then confirm the shot appears under the sequence in the tree.

**Gotcha:** A shot created outside a sequence will not inherit the sequence schema, so statuses and custom attributes may be missing.

### Recipe 2: Launch a review session and sync playback

Run a synchronized review so artists and supervisors see the same frame.

1. Select the shots or versions in the Versions view and click Review.
2. In the Review dialog pick participants and set the session name.
3. Click Start Session to open the review player.
4. Use the transport controls to scrub, draw notes, and post feedback live.
​
**Gotcha:** Review playback syncs over the network, so clients on a throttled VPN will drift by several frames.

### Recipe 3: Import published versions from a render output

Attach rendered files to an existing asset as new versions for review.

1. In the Assets panel select the target asset and open the Versions tab.
2. Click Import and browse to the render output folder.
3. Choose the file pattern and let Ftrack group frames into versions.
4. Set the version status and press Upload.

**Gotcha:** Mixed frame numbering in the source folder splits one intended version into several partial versions.

### Recipe 4: Build a task schedule with dependencies

Assign tasks with start and end dates so the schedule reflects real dependencies.

1. Open the Tasks tab and select the parent asset or shot.
2. Click Add Task and pick a task type such as Compositing.
3. Set assignee, start date, and duration in the task editor.
4. Open the Gantt view and drag the dependency handle to the blocking task.

**Gotcha:** Moving the parent task dates does not shift child tasks unless dependency links are explicitly set.

### Recipe 5: Run a report on shot status

Generate a status report across a sequence for a production meeting.

1. Open the Reports panel and choose New Report.
2. Select the Sequence scope and add columns for status, assignee, and due date.
3. Apply a filter on status not equal to Approved.
4. Click Export and save as CSV or PDF for distribution.

**Gotcha:** Report filters run against cached data, so refresh the project first to avoid stale statuses.

### Recipe 6: Set up a custom attribute for department tracking

Add a studio-specific field so shots carry department metadata.

1. Open Settings and go to the Attributes section.
2. Click Create Attribute and choose the Shot entity type.
3. Set the type to enumeration and enter department values.
4. Save, then add the attribute to the shot schema so it shows in the Details panel.

**Gotcha:** Adding an attribute to the schema does not backfill existing shots, so bulk-edit them or the field stays empty.

## FAQ

### Can Ftrack Studio run against an on-premise server?

Yes, the desktop client connects to a studio-hosted Ftrack server. Point the client at the server URL during first launch and authenticate with your studio account.

### Does the review player support annotations on video files?

Yes, the built-in review player supports drawing, text notes, and frame-accurate comments on both image sequences and common video formats.

### How are versions linked to tasks?

Versions carry a task link when uploaded through the review or import flow. If a version is uploaded without a task, use the version editor to attach it manually.

### Can reports be scheduled to run automatically?

Yes, saved reports can be scheduled from the Reports panel with a recurrence and recipient list. Scheduled reports are delivered by email in the chosen export format.

## Notes

Ftrack Studio is a product of Ftrack AB. Windows and Windows 11 are trademarks of Microsoft Corporation. Feature names, menus, and dialogs referenced here reflect the Ftrack desktop client and may differ between releases.

<!-- m:6fb5777535 -->
