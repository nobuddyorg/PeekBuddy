window.BENCHMARK_DATA = {
  "lastUpdate": 1796291587863,
  "repoUrl": "https://github.com/nobuddyorg/PeekBuddy",
  "entries": {
    "owner PC": [
      {
        "commit": {
          "author": {
            "name": "Matthias Eggert",
            "username": "besessener",
            "email": "8039350+besessener@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "10deecdafb6b8d02604a2ef5c0fa06e776fbac13",
          "message": "feat: publish owner PC reports to gh-pages (#84) (#429)\n\nAdd the owner-pc workflow: a report committed under perf/owner-runs\non main becomes one point per budget row in the owner-pc series.\nDocument that a published report keeps the default 60 s idle window.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-08T22:14:13Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/10deecdafb6b8d02604a2ef5c0fa06e776fbac13"
        },
        "date": 1794176892633,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine.handles.stable",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "engine.idle.cpu",
            "value": 0,
            "unit": "%"
          },
          {
            "name": "engine.idle.wakes",
            "value": 7.994676877645634,
            "unit": "per min"
          },
          {
            "name": "engine.private_bytes.burst",
            "value": 221.71875,
            "unit": "MB"
          },
          {
            "name": "engine.private_bytes.idle",
            "value": 2.953125,
            "unit": "MB"
          },
          {
            "name": "engine.ready.warm",
            "value": 157.474,
            "unit": "ms"
          },
          {
            "name": "engine.startup.cpu",
            "value": 70.3125,
            "unit": "ms"
          },
          {
            "name": "engine.startup.disk_read",
            "value": 0.01648,
            "unit": "MB"
          },
          {
            "name": "event.latency.p50",
            "value": 446.526,
            "unit": "ms"
          },
          {
            "name": "event.latency.p99",
            "value": 8852.9524,
            "unit": "ms"
          },
          {
            "name": "ingest.undetected_loss",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "viewer.first_frame.median",
            "value": 372.2215,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "8039350+besessener@users.noreply.github.com",
            "name": "Matthias Eggert",
            "username": "besessener"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": false,
          "id": "5a48f4ce10123d61fa90e428435cebd4a4cabe83",
          "message": "perf: owner PC run of v1.0.0 (#511)\n\nperf-baremetal.ps1 on the owner PC (Windows 11 26300, Intel\ngraphics, Defender real-time on) against the published x64 exe,\nwith the harness of CI run 44196527589 (attested). Warm ready 104\nms, startup CPU 62.5 ms, idle 0 wakes and 2.9 MB, handles stable,\n1M-row viewer frames p95 1.2 ms, first frame 153 ms. latency-10k:\nthe generator reaches 3.2k events/s, p50 108 ms, p99 1.7 s, peak\n153 MB (v1.0.0, before #509).\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-18T06:47:59Z",
          "tree_id": "c4b970c7b62e53d41f32d2c3b23b2d286847b58d",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/5a48f4ce10123d61fa90e428435cebd4a4cabe83"
        },
        "date": 1794985350622,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "engine.handles.stable",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "engine.idle.cpu",
            "value": 0,
            "unit": "%"
          },
          {
            "name": "engine.idle.wakes",
            "value": 7.994676877645634,
            "unit": "per min"
          },
          {
            "name": "engine.private_bytes.burst",
            "value": 221.71875,
            "unit": "MB"
          },
          {
            "name": "engine.private_bytes.idle",
            "value": 2.953125,
            "unit": "MB"
          },
          {
            "name": "engine.ready.warm",
            "value": 157.474,
            "unit": "ms"
          },
          {
            "name": "engine.startup.cpu",
            "value": 70.3125,
            "unit": "ms"
          },
          {
            "name": "engine.startup.disk_read",
            "value": 0.01648,
            "unit": "MB"
          },
          {
            "name": "event.latency.p50",
            "value": 446.526,
            "unit": "ms"
          },
          {
            "name": "event.latency.p99",
            "value": 8852.9524,
            "unit": "ms"
          },
          {
            "name": "ingest.undetected_loss",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "viewer.first_frame.median",
            "value": 372.2215,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "8039350+besessener@users.noreply.github.com",
            "name": "Matthias Eggert",
            "username": "besessener"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21ff36604f2e4a9e3a1f6219d198a999815a0933",
          "message": "perf: run startup and idle gates with 10 watches (#701)\n\n* perf: run startup and idle gates with 10 watches\n\nThe startup and idle scenarios launched an engine with an empty data\ndirectory, so every engine.ready, startup, idle and idle-memory number\nwas that of an engine watching nothing. The harness now writes ten\nwatched trees of 110 entries, a settings.toml that watches them with\na preset and a rule, and refuses a run whose probe did not count ten\nWatcherArmed milestones. The detail JSON reports watchersArmed.\n\nThe budget rows describe that workload (a test holds them to it), the\nmemory row no longer claims to subtract the notification buffers, and\nthe six rows are provisional until an owner run calibrates them.\n\nCloses #671\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* docs: drop a doc link to a Windows-only item\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* perf: calibrate the 10-watch rows on the owner PC\n\nThe report is of a local release build on the owner's PC, with ten\nwatches armed in every startup and idle run.\n\nThe idle memory row excludes the notification buffers again, as it did\nbefore: the harness writes the buffer size of its watches, subtracts\nexactly that and reports both numbers.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* perf: drop the byte order mark of the report\n\nThe editorconfig check refuses it; earlier reports have none.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-03T09:36:45Z",
          "tree_id": "90aaafb9d657ced36612ea232b33410b6e03fdfd",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/21ff36604f2e4a9e3a1f6219d198a999815a0933"
        },
        "date": 1796291587055,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "capture.rearm_latency",
            "value": 63.434,
            "unit": "ms"
          },
          {
            "name": "engine.handles.stable",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "engine.idle.cpu",
            "value": 0,
            "unit": "%"
          },
          {
            "name": "engine.idle.wakes",
            "value": 0,
            "unit": "per min"
          },
          {
            "name": "engine.private_bytes.burst",
            "value": 18.85546875,
            "unit": "MB"
          },
          {
            "name": "engine.private_bytes.idle",
            "value": 6.51171875,
            "unit": "MB"
          },
          {
            "name": "engine.ready.warm",
            "value": 240.932,
            "unit": "ms"
          },
          {
            "name": "engine.startup.cpu",
            "value": 187.5,
            "unit": "ms"
          },
          {
            "name": "engine.startup.disk_read",
            "value": 0.069534,
            "unit": "MB"
          },
          {
            "name": "event.latency.p50",
            "value": 104.3516,
            "unit": "ms"
          },
          {
            "name": "event.latency.p99",
            "value": 488.7753,
            "unit": "ms"
          },
          {
            "name": "ingest.undetected_loss",
            "value": 0,
            "unit": "count"
          },
          {
            "name": "viewer.first_frame.median",
            "value": 177.489,
            "unit": "ms"
          },
          {
            "name": "viewer.frame.max",
            "value": 5.398,
            "unit": "ms"
          },
          {
            "name": "viewer.frame.p95",
            "value": 3.872,
            "unit": "ms"
          },
          {
            "name": "viewer.frame.p99",
            "value": 4.884,
            "unit": "ms"
          }
        ]
      }
    ]
  }
}