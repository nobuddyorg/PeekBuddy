window.BENCHMARK_DATA = {
  "lastUpdate": 1798882339116,
  "repoUrl": "https://github.com/nobuddyorg/PeekBuddy",
  "entries": {
    "benches (windows-2025)": [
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
          "id": "959a6c291ee389ff5eae9e7c8d361ec9f92f5dea",
          "message": "test(store): kill writer mutants (#239)\n\nTests for the error texts, id sequence, page count, WAL\ntruncation, catalog rows after restart and rotation, size cap\nwith WAL, kind column, node file ids, carried cursors and\nthe system-row flush. Equivalent mutants are excluded with\nreasons.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-31T05:48:41Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/959a6c291ee389ff5eae9e7c8d361ec9f92f5dea"
        },
        "date": 1793435677815,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1874.5600568600612,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 692.5435987855188,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3457.2296890164153,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3560.469579911343,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5961.9268159091425,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3149321339779528,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.990241380390553,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3526694.53125,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64545.936798318085,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4493045.238095239,
            "unit": "ns"
          }
        ]
      },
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
          "id": "825e1de0ab35a6359d6c9fc95ff43f9df9c90311",
          "message": "ci: fix heavy cases, Miri time and the vhd check (#243)\n\n* ci: lower the nightly heavy cases and give Miri time\n\nAt 200 cases three property tests time out on the hosted\nrunner; 40 fits. Miri was cancelled at 45 minutes.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test(engine): check the vhd is mounted before watching\n\nThe nightly detach said already detached and the watch never\nchanged state, so the test may have watched a plain folder.\nFail early with diskpart's own view when the mount folder is\nnot on the virtual disk.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-31T13:02:32Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/825e1de0ab35a6359d6c9fc95ff43f9df9c90311"
        },
        "date": 1793525196222,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1871.5696020061541,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 717.2021561282603,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3480.5063371829074,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3575.078238200682,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5986.097022282191,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3145999974794352,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.989855056536506,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3542867.619047619,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64329.60114788594,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4562301.041666666,
            "unit": "ns"
          }
        ]
      },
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
          "id": "d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3",
          "message": "test: record real traces, corpus and contracts (#287)\n\nCloses #270",
          "timestamp": "2026-11-02T09:37:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3"
        },
        "date": 1793612487612,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1960.820700046032,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1212.9675731390937,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2885.5222234447992,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2952.258505670566,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5501.83061870189,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.35499447206402807,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 6.197647650748151,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 22.349576831538926,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3633703.854166667,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62469.72986937831,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4457973.541666667,
            "unit": "ns"
          }
        ]
      },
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
          "id": "4e36337144cb7c4bd3cec1cfab240129a21fdf4d",
          "message": "fix(engine): watch a lost root's remaining path (#312)\n\nPart of #277",
          "timestamp": "2026-11-03T09:23:44Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e36337144cb7c4bd3cec1cfab240129a21fdf4d"
        },
        "date": 1793705364210,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1873.3405846213182,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 719.0210679563037,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3479.2637608800433,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3575.9754178140765,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5978.475634281143,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31581916687465916,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.991214007217202,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.818739698024963,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3815522.7604166665,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64364.11520431542,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4491316.555059524,
            "unit": "ns"
          }
        ]
      },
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
          "id": "4e8f1ad0cffccf28d49a35b70acbc63c732d39b6",
          "message": "test(store): pin the log size and the pragmas (#334)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-04T10:59:55Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e8f1ad0cffccf28d49a35b70acbc63c732d39b6"
        },
        "date": 1793793028296,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1742.7199986475434,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1027.0438980819965,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3281.462721019409,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3108.951263848533,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5297.630463520141,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3304853755483037,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 13.823501997932109,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 24.039460267013332,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3673237.261904761,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 49541.58491988224,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3885970.8333333335,
            "unit": "ns"
          }
        ]
      },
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
          "id": "1fb32b54db3a63e72f95019ed223b13dad455660",
          "message": "feat(viewer): fall back to wgpu without OpenGL (#349)\n\nx64 starts with glow and starts again with wgpu/DX12 when\nglow cannot start. CI runs the fallback on hosted runners.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-05T09:06:53Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/1fb32b54db3a63e72f95019ed223b13dad455660"
        },
        "date": 1793874932112,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1871.6906174830451,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 718.269021831666,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3461.82755399128,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3565.917066920757,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5973.163141630417,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3147800922719629,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.992070914371091,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.858168032167377,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3648185.0347222225,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64383.882757713705,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4539417.291666667,
            "unit": "ns"
          }
        ]
      },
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
          "id": "6e0aabea38a937f64ceb8caee26fd64dd73befc4",
          "message": "fix: lockfile of the tracy features, close the viewer test (#364)\n\n* fix: commit the lockfile of the tracy features\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: close the viewer until none comes back\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: give the viewer tests steps to settle\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T09:21:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/6e0aabea38a937f64ceb8caee26fd64dd73befc4"
        },
        "date": 1793957808038,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1881.7490174360428,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 721.0527920167259,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3478.7539876656338,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3571.1579512259395,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5981.273985218442,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3152645452657118,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.9924014303722934,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.811664717229096,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3656990.238095238,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64545.947918431906,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4547574.642857143,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c7872b7274bf760a92cf0cbc229a8042fc2fd794",
          "message": "fix: keep beta quiet about the unused mimalloc (#391)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T23:56:21Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c7872b7274bf760a92cf0cbc229a8042fc2fd794"
        },
        "date": 1794041856382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1524.1699859392631,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 956.0323180877358,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2295.277290553202,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2374.476584929693,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4289.535410115304,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27515772213670486,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.7736648349771205,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.73352415083739,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3047912.0052083335,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 47854.91974494283,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3374582.5,
            "unit": "ns"
          }
        ]
      },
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
          "id": "210dc68a8c850a46ffb2738b228407b4215d0b5a",
          "message": "feat(core): rule model and evaluator (#81) (#416)\n\n* feat(core): rule model and evaluator (#81)\n\n[[rule]] in settings.toml with validation, a zero-allocation evaluator\n(threshold in a window, cooldown, clock injected) and the placeholder\nsubstitution of the run-a-command action, one argument per placeholder.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(bench): name the rules budget like its bench\n\nbench-ab looks the budget row up by the bench name.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-08T01:07:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/210dc68a8c850a46ffb2738b228407b4215d0b5a"
        },
        "date": 1794129186382,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1394.2788171262396,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 419.9889183989619,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1170.010782302999,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1197.1751833693331,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2061.5583317098562,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.22436945503643846,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 9.626490954177669,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 11.3921241567318,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 26156.867324064333,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2001664.230769231,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 33447.4150462772,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2289125,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 299525,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 339550,
            "unit": "ns"
          }
        ]
      },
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
          "id": "cab1b6e58335300faf3b81bf0c297d4cbb03fb54",
          "message": "feat: viewer frame times over 1M rows (#84) (#431)\n\nAdd --viewer-probe-scroll: the viewer wheels its log in a real window\nand reports the app time per frame and the gaps between frames. The\nperf_driver test viewer_frames builds a 1M-row store and runs it,\nxtask perf --scenario viewer-frames turns it into the viewer.frame\nrows, and perf-baremetal.ps1 -Driver runs it on the owner PC.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T08:25:15Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/cab1b6e58335300faf3b81bf0c297d4cbb03fb54"
        },
        "date": 1794218496954,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1479.0093324678378,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 448.43007793358845,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1246.039835453916,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1264.091523087482,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2199.2619793460235,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.24092340987482413,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.311904294067709,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 12.11931538825056,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 28083.154549216728,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2003378.7566137565,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 35929.25806405896,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2416144.1567460317,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 295825,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 344150,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794305262831,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1971.7889791464986,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 760.2015463444433,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3496.214562846002,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3582.2083053289825,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 6426.93813466655,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31631919518559937,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.992548689190015,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.69685463257374,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 36728.53397384654,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3404282.6041666665,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62804.27546897027,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4406923.75,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 524300,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 656350,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794389953067,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1451.843443893049,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 434.86572951456924,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1222.175262459159,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1239.2645642761913,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2149.8192996127586,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2329343800826844,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.042078339266908,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 11.761349231371012,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 26992.12183667493,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2076100,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 34901.8063272038,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2354288.869047619,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 298600,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 339075,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794477888934,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1961.805554291163,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 741.417498928911,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3494.8611261304063,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3573.0731313945425,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 6409.987814693473,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3166993516562085,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.987602817526729,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.69311415321385,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 37383.900512860564,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3473986.977040816,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 63037.12291965997,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4212201.884920634,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 576850,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 635925,
            "unit": "ns"
          }
        ]
      },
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
          "id": "fea96fd1d7073920800ec805bb1962809b290430",
          "message": "chore: move to Rust 1.100 (#83) (#452)\n\n* chore: move to Rust 1.100 (#83)\n\nBump the toolchain, msrv and rust-version to 1.100.0. The new\ncargo::unused_dependencies lint replaces cargo-machete, which goes\nfrom CI and the crate metadata. Builds take only crate versions that\nare a week old (registry.global-min-publish-age).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* ci: warn only in the bench compile step (#83)\n\ncargo bench --no-run builds no test targets, so the dev-dependencies\nlook unused to the new cargo lint and the denied warning failed the\nlint job. The clippy steps build every target and still deny it.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T09:22:11Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/fea96fd1d7073920800ec805bb1962809b290430"
        },
        "date": 1794564305975,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1963.8345847788264,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 757.9585664367878,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3500.5367496449026,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3579.930500205878,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 6398.352275413381,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31613585653482357,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.990262301624705,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.746265384108092,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 36377.679812215814,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 4381208.258928571,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62443.50711641986,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4413668.402777778,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 601775,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 650000,
            "unit": "ns"
          }
        ]
      },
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
          "id": "188cd92f031a68fb17a8e2370fab9a4d853d7791",
          "message": "test: UI Automation smoke of the viewer (#71) (#456)\n\n* test: UI Automation smoke of the viewer (#71)\n\nAdd a UI Automation client to peekbuddy-win (feature uia) and an\ne2e test that starts the viewer, finds its window by title and walks\nthe welcome screens and the log screen by control name: Next, Skip,\nCompact, Settings, then closes the window and expects status 0.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* style: sort the peekbuddy dev-dependencies\n\ncargo-sort wants peekbuddy-win after peekbuddy-testkit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: add the contract of the UI Automation client\n\ncheck-contracts wants a Contract section on a public type that\nimplements Drop.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T16:12:43Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/188cd92f031a68fb17a8e2370fab9a4d853d7791"
        },
        "date": 1794647437213,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1444.9730689376602,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 439.20821608528496,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1218.5522558583957,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1242.7022386523188,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2143.472991781329,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.233610894332254,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.02414083984441,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 11.916556691435176,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 27409.548373192927,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2027635.7295482296,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 35026.263314536336,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2392029.166666667,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 303650,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 350375,
            "unit": "ns"
          }
        ]
      },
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
          "id": "eb945265c259cfc66e0208346b4ee4cd1e5c4bbb",
          "message": "fix: find the last walk past a burst of rows (#475)\n\nThe live lookup read the newest finish row with one filtered page and\nignored its resume cursor, so after about 50k rows since the last walk\nit found none and skipped the deleted-path check. It now follows\nresume, starts at the walk's start row and reads the rows of cancelled\nwalks too. A nightly test overflows in the middle of a burst.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-15T09:26:42Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/eb945265c259cfc66e0208346b4ee4cd1e5c4bbb"
        },
        "date": 1794735726504,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1572.7855665440875,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 926.3071941391704,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2278.584946590732,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2273.7605871114974,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4655.931488078502,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2751174875602316,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.78300717335899,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 18.098522752708313,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 29244.75755124056,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2815658.2407407407,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48105.845827923666,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3263081.6666666665,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 405400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 486075,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "b94413233446ea8de2a729b605ebc6a98c9fece8",
          "message": "build(deps): Bump release-plz/action from 0.5.144 to 0.5.148 (#439)\n\nBumps [release-plz/action](https://github.com/release-plz/action) from 0.5.144 to 0.5.148.\n- [Release notes](https://github.com/release-plz/action/releases)\n- [Commits](https://github.com/release-plz/action/compare/8b5bf233ecb5779f63508db7cd050e948ee77cc2...66b324fd6c72d05d2a08568492ecdd62bfb8a62b)\n\n---\nupdated-dependencies:\n- dependency-name: release-plz/action\n  dependency-version: 0.5.148\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-16T07:39:36Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/b94413233446ea8de2a729b605ebc6a98c9fece8"
        },
        "date": 1794826826205,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1751.0660188781017,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1077.3273572773135,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3143.9064933415366,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3197.055935155847,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5956.866146013149,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3440931889763985,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.330255067108576,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 25.504154007992273,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 32003.6146226872,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 4174587.006802721,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 52093.06537806972,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3931434.375,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 593000,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 688775,
            "unit": "ns"
          }
        ]
      },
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
          "id": "f08653f6a71669155ebf6eee1a875aa154b5943d",
          "message": "chore: prepare v1.0.0 (#496)\n\n* chore: prepare v1.0.0\n\nVersion 1.0.0, the CHANGELOG section with the known limitations.\nRelease smoke on a release build of main: 7 of 7 checks pass; no\nnetwork connection in a 10 minute run; nightly 43950461833 green.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore: name the release in every changelog group\n\nmarkdownlint MD024 rejects the same group heading in two releases.\nThe group headings carry their version, in the template and in the\n1.0.0 section, so every heading in the file is unique.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:20:46Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/f08653f6a71669155ebf6eee1a875aa154b5943d"
        },
        "date": 1794913050018,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1555.8934161924524,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 947.3733531746329,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2262.3932718361903,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2291.1728434027564,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4606.179825241352,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2747895732548258,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.810045163252845,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.31886987342159,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 28905.253578200034,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2840774.074074074,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48409.4209987631,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3275685.5833333335,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 368750,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 491400,
            "unit": "ns"
          }
        ]
      },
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
          "id": "22edfd7c71251f88f61ea679eaab09fbf60fcf23",
          "message": "ci: exclude the mutant that freezes the runner (#513)\n\nMutation shard 30 lost its runner with no log on slice 212 of the\nnightly of 2026-11-17 and slice 213 of 2026-11-18. Both slices hold\nsuspend.rs, and != for == on the owner of a thread makes\nsuspend_process suspend every thread of every other process, the\nrunner agent included. Listed with a comment like the other runaway\nmutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-18T09:13:40Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/22edfd7c71251f88f61ea679eaab09fbf60fcf23"
        },
        "date": 1795002285283,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1476.7158940641934,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 445.4871341126775,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1254.3609534984425,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1273.951784494298,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2193.4730413896395,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.23850091434642345,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.220331679042975,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 12.427846468102466,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 27520.40132892216,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2222018.291170635,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 35188.16364796126,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2446460.476190476,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 333875,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 364375,
            "unit": "ns"
          }
        ]
      },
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
          "id": "41ff7b00c387f20ea4409388abcb6a1202a85c83",
          "message": "test: pin the reconcile lookup of the live log (#527)\n\nThe lookup that finds where a walk reads the live rows from had 11\nmissed mutants (#365). Nine tests on a real store: the newest walk\nthat was not cancelled, a baseline, two roots (one inside the other),\nmore rows than a page, a callback that stops. Mutants on live_log.rs:\n37 caught, 0 missed; one equivalent mutant is excluded.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T10:13:14Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/41ff7b00c387f20ea4409388abcb6a1202a85c83"
        },
        "date": 1795084565654,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1551.7596616030426,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 946.4541700511713,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2268.8257455654257,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2301.4084829562785,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4613.730892201631,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27461678673019385,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.791613547411133,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.289412302309493,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 28783.798309178746,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3011948.765432099,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48357.05417759135,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3249384.6666666665,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 357475,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 426100,
            "unit": "ns"
          }
        ]
      },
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
          "id": "4c76d6913ce690540eaedb3bd273ed9a6691a40c",
          "message": "fix: read live rows from the start time of a walk (#542)\n\nThe row that starts a walk is written after live rows of events\nthat came a moment later. The next walk read the live rows after\nits id and missed entries made after their directory was listed and\ndeleted in a gap (#535). It now reads from the newest row older than\nthe start time less 10 s.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T19:49:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4c76d6913ce690540eaedb3bd273ed9a6691a40c"
        },
        "date": 1795169717154,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1500.2724321046126,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 452.2107932416331,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1275.2171885537896,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1287.4098816688586,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2322.1643285751043,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.24205506373727526,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.463508758404206,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 12.40388297757978,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 28150.401730903617,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2199788.541666667,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 35757.78997439875,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2478395.595238095,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 324925,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 371250,
            "unit": "ns"
          }
        ]
      },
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
          "id": "9675ba8dc8b3038b2e052706d79e93393c7ec2ce",
          "message": "test: show engine.log when the engine hangs (#568)\n\nThe second-engine test fails on the arm64 runner about one run in\nfour because the first engine is still running 10 s after the close.\nPut its engine.log in the failure so the next run shows where the\nshutdown stood.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T09:07:06Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9675ba8dc8b3038b2e052706d79e93393c7ec2ce"
        },
        "date": 1795258117322,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1930.6143815809255,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1058.4380464806027,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2798.048418567363,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2899.740452439316,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5308.280951838454,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2933204787984366,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 12.811719805131368,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 22.23063434393501,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 36844.07486374905,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3996691.7261904767,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 54678.95994872581,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3990671.25,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 502800,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 661450,
            "unit": "ns"
          }
        ]
      },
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
          "id": "bc942ff3d705b603a67294078be324271350c287",
          "message": "docs: defer the service mode and attribution (#577)\n\nADR 0018 gets an amendment: no service mode (#79) and no process\nattribution (#80) after v1.1.0. They would ship unsigned since #74 is\nnot planned, they add a SYSTEM pipe as the first privilege boundary,\nand no user asked. ADR 0012 notes #74; the viewer reference drops the\npromise of a process column.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T22:14:19Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/bc942ff3d705b603a67294078be324271350c287"
        },
        "date": 1795342559494,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1945.1970279499274,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 750.3658272581074,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3143.4067643228395,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3208.5586880910114,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5770.33879991679,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31872889268423377,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.993613814229185,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.9840646036682,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 37109.43215652327,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3971542.431972789,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64777.413569144686,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4338895.238095239,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 555125,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 671625,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795432678459,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 2026.0376381633441,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 761.6482028659607,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3138.316177917125,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3213.665340041076,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5789.868138217029,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3198592900831509,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.993342704744028,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.730800313849663,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 37161.896486107675,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3381566.6220238097,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62807.30709029955,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4214490.416666667,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 581775,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 659350,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795525135503,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1790.9704109469499,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1069.35568494755,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3117.7460983837527,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3183.2823732482807,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5826.628703374759,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3439934250480453,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.362674872069256,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 28.023865498099703,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 32661.451861979003,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3760668.9455782315,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 53703.65760192966,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3780347.5,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 528175,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 633525,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795606539626,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 2015.8953858095574,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 758.9987746056995,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3153.855456462208,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3206.374430143973,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5774.197599679392,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3224427620885689,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.99246632375991,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.772939802252232,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 37229.602615551004,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3361492.5595238097,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62890.878700026326,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4206666.40625,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 596800,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 628000,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795691408747,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1985.9443666466416,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 740.9583223289405,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3129.167847303779,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3200.3560304015728,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5747.393772202886,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31471010334425065,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.987934193989069,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.675881616011203,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 37300.079239965606,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3323241.398809524,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62813.7567349138,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4289528.571428571,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 482950,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 660100,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795777558500,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1254.7245231307606,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 761.6054436546169,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2324.600366844669,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2290.3277816769423,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 3891.474675564981,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.24253485929811266,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 9.227275157851519,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 16.778578042511054,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 22990.324098542267,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2918135.4166666665,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 37464.75978618689,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2635755.5555555555,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 365750,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 388750,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795862568281,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1597.1015330482594,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 911.2978338167288,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2387.2293886159036,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2391.013811520472,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4736.205057654917,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27485734590522376,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.776741671783718,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 18.41787640452262,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 29612.514349757002,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2812670.524691358,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48281.76248681355,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3248870.25,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 368650,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 477475,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1795948961575,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1584.5707516084753,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 974.3814534473001,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2392.2905674630542,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2379.7279772548336,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4691.368191901207,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27495374568229797,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.7953039598113305,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.307960876088053,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 29284.962469765,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2805587.5925925924,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48536.581968478524,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3274524.666666667,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 371900,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 471550,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796039662612,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1583.84975111545,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 915.5214835929789,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2384.2767471968573,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2343.4035019281973,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4697.494199622167,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2746989250811433,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.78945143538513,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.352225822133388,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 29244.651946491984,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2805830.3703703703,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48441.35760869565,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3272225,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 355850,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 476600,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796156636157,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_names",
            "value": 1583.2466631626608,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 903.0511988709483,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2320.1096397775536,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2345.9944701210284,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4702.354727565223,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2746858182165909,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.809234972050145,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.288821476557228,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 29283.997548596733,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2936629.513888889,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48468.579260408515,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3257666.6666666665,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 351400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 469825,
            "unit": "ns"
          }
        ]
      },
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
          "id": "9c91f0649f814f24fd5209000a4d272ac58692c3",
          "message": "perf: bound the Changes result and slim grid rows (#729)\n\nA diff keeps at most 100,000 lines of each kind, with the place of a\nline's path in 24 bytes; its counts are of everything. A grid row\nkeeps its path once unless the text had to be escaped. The memory\nbench uses long paths, fills the view and measures a diff.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T23:15:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9c91f0649f814f24fd5209000a4d272ac58692c3"
        },
        "date": 1796258898961,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1232.8292728192896,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 731.0681188015283,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 745.2282644690395,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 921.3732186587424,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.13148876679715,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2405.7004256704204,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2341.465544921925,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4709.0364783743,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2749787441918387,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.786881504209581,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 847885.9953703703,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 18.034384371765597,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10608.055575505565,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14602.322165612884,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2766758.5714285714,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48597.924966529165,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2996823.055555556,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2452850,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3089992.5,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 683419.0964590965,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 344375,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 354900,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c170516cdaf60669d8b1c7aa722f0a1008ddb49a",
          "message": "perf: fold small batches in the writer's group (#747)\n\nSince trickle commits wait 50 ms, the writer holds up to 64 batches of\none event each, every one in storage for 256 events (57 KB). The engine\nwent from 9.0 to 11.7 MB of private bytes under a steady load.\n\nA batch of at most 16 events is copied into the one before it in the\ngroup and its storage goes back to the pool.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T02:39:45Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c170516cdaf60669d8b1c7aa722f0a1008ddb49a"
        },
        "date": 1796354961083,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1647.3190699304603,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 915.2153438033984,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 928.2301599684288,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 720.9216345721422,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.829337291533996,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3134.509018794114,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3203.550098519588,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5763.504784854917,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31539321389037217,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.990159637478001,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1179015.234375,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.398248932949528,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12507.089432113557,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17944.511559632847,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3534316.071428572,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 64818.243659684806,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3930328.125,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3216650,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3873287.5,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 863478.9342403628,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 470275,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 498450,
            "unit": "ns"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796469472699,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1570.4518117101165,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 920.6610160636042,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 935.9277639547943,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 720.8380699240054,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.86432649220639,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3126.7519669070152,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3201.518722950835,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5766.851936835026,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31512190761544023,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.988782447406816,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1146198.3403361347,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.37821064195849,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12491.000913500968,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17378.22863314835,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3573406.261160714,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 63019.20229828043,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3833145.625,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3234475,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3884083.6805555555,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 868964.4791666666,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 471600,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 518175,
            "unit": "ns"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796553675578,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1233.8333686335623,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 741.0770269266638,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 758.3466775372608,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 857.1374365016508,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.224322285259255,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2435.1006210414844,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2453.6642649219903,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4735.397415151339,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2761285962506673,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.808975750722782,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 846903.2390873017,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 18.200295430553723,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10755.316684383499,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14820.687660464253,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2828163.874421296,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48753.2887791853,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2991812.4305555555,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2621200,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3050007.638888889,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 684613.0698005698,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 363825,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 371150,
            "unit": "ns"
          }
        ]
      },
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
          "id": "2321f5d6741fe895dffe6f5a769cf208c3643a0a",
          "message": "ci: monthly Dependabot, drop the merge queue (#758)\n\nAuto-merge never completed here: auto-merge.yml enabled it with the\nbuilt-in token, which cannot add a pull request to a merge queue, so\nevery Dependabot PR waited until the owner queued it by hand (#753 and\n#754 sat green for three days). The owner removed the merge queue from\nthe main ruleset; this brings the repository in line.\n\n- rulesets/main.json: the merge_queue rule is gone, matching the live\n  ruleset. Required checks, linear history, squash-only and the\n  code-scanning rule are unchanged.\n- ci.yml, codeql.yml: the merge_group trigger had no other use.\n- dependabot.yml: all four ecosystems move from daily to monthly, with\n  the cooldowns unchanged. GitHub Actions and pre-commit bumps below a\n  major form one group each, so a group never reports as a major and\n  auto-merge.yml's rule still applies to it. cargo stays as it is: the\n  rule reads the previous version to hold back 0.x minor bumps, which a\n  group would hide.\n- dependency-policy.md and CONTRIBUTING.md state the new cadence and no\n  longer mention the merge group.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomM4wutSZAdZYAFHACu\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-07T10:59:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/2321f5d6741fe895dffe6f5a769cf208c3643a0a"
        },
        "date": 1796645438897,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1572.560485001692,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 925.1290141751225,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 938.3495177467605,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 720.5396580853314,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.78966418863623,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3125.0877899211973,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3202.0894476509743,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5756.375234124267,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31515941145257914,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.995360200457562,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1149598.1944444445,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.39080941658475,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12528.471387158383,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17407.934003315077,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3298789.800347222,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62819.876898392075,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3884730.431547619,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3209700,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3738874.1666666665,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 862647.1875,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 462400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 487000,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796737558356,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1587.4762435228326,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 938.5227009675668,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 959.8656309136384,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1263.105235364125,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 37.582937468251714,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3010.6599606735367,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2985.38177292436,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 6075.272661363364,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.35480258012166765,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 6.190712259632396,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1084808.9015151514,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 23.094933693057165,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 13678.497148813134,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 19038.711763095504,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3504272.619047619,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62601.84130398825,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3823610.9375,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3156400,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3889833.875,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 884360.9508145363,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 446100,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 465375,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796829579248,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1196.6418438321466,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 690.6177839420255,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 689.5176261486547,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 889.5777631967119,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 30.18529775294656,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2595.871457888873,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2646.8524312376794,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4852.517698430576,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2840547901195024,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 11.912331690594293,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 941244.652014652,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 23.050792272581266,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 9363.700881795023,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 13116.848575021697,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3104691.6319444445,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 42823.615529779985,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2879424.3333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2406000,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3427855.798611111,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 632000.8391000079,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 391400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 397700,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796922891162,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 862.8792913987593,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 535.6209154324065,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 538.4104437992203,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 448.20240267299187,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 22.771511409020597,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1241.485461644853,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1246.4124581916456,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2199.906975981906,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.23959568967274084,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.273858933949386,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 580859.0233214498,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 12.152639580310634,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 8046.022889657665,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 10649.60294215539,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2001502.4877899876,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 35841.54065499898,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2219857.886904762,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 1688150,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 2411192.8571428573,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 466574.25715188874,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 284800,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 283800,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797014573954,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1429.3988389268266,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 824.0331568282792,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 826.5288150470952,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1069.4555532206155,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 35.99301412835998,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3110.886887882946,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3179.367663544127,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5833.6575723716,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.34018019518710485,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.28290523286049,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1131076.9181286548,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 27.589671105415,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 11248.775282835602,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 15720.934039231684,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3665980.119047619,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 51253.33316613162,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3492329.1666666665,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2887575,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 4054545.365079365,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 758263.2013457557,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 470500,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 512025,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797095387620,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1253.0792299805346,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 743.5293601602255,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 749.3550745621501,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 921.4783776253742,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.221343447098555,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2381.1811315197583,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2385.4310619707385,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4805.727438609725,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27781467145660754,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.837844879780866,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 866429.6311802233,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 18.23168408364396,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10864.952721805887,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14935.891161387419,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2906487.7546296297,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 50257.58446611505,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3047228.777777778,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2515875,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3237327.6388888885,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 708884.375,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 353100,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 365525,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797178692062,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1234.4303724035276,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 731.2751062772213,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 748.3028961631144,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 919.6910702581306,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.136491897009563,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2380.3231171799944,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2353.533639720931,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4682.51827900139,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27509087448652547,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.785461058724621,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 831975.9259259258,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.847432436021805,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10668.138637887254,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14807.532545661154,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 4054273.8293650793,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48712.15939011968,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2955436.3333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2572000,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3155852.708333333,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 688643.8186813187,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 348900,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 363375,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797270446889,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1427.9037119632205,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 825.2323036783824,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 824.543305748158,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1068.9696374091986,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 36.08551965935504,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3110.392674479006,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3181.223486982945,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5822.642867833894,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3412374582262836,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.2788773948395,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1129649.9523809524,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 27.572009927081638,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 11245.822065882436,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 15724.208240864958,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3740972.6587301586,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 51340.157097954965,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3522994.0595238097,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2898750,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 4093250.8333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 759411.67184265,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 450100,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 480425,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797371878688,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1233.4372790405707,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 730.4545539061511,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 743.86976499483,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 941.4292644090315,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.123223514494228,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2341.4814951567078,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2364.4122304073144,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4699.713057505678,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.27479262276410743,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.795658877306545,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 830656.1458333333,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.8409284668125,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10648.57026490089,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14769.738584695311,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2914027.191358025,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48501.087916874065,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2945467.1428571427,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2485400,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3115899.6527777775,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 681068.1276709401,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 347925,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 357550,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797428649648,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1420.092263530727,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 819.9093277563529,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 815.6825870333524,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1056.7679614816852,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 35.692824740404774,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3083.150099297869,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3156.00389476486,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5791.2465248330245,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3372357315070399,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.15998647386367,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1127314,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 27.34584568893672,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 11104.96471263227,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 15601.458235168131,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3739997.5198412696,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 50962.65815027062,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3508888.375,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2882775,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 4072278.174603175,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 744603.593426501,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 459575,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 481950,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797497672674,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1332.53029877259,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 733.352265585477,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 750.761653267662,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 969.3099234207273,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 36.901805424758095,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2900.117302451668,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2822.375319427934,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4834.906812678743,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.30183687438919055,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 11.618249743825926,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 968433.066933067,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.0372692355636,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 9667.535269888107,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14319.88364347641,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3962707.3003472225,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48032.19808573865,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3080930.5,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2991275,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 4009785.5833333335,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 696454.0064102565,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 415325,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 542450,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797582927539,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1148.3771660105292,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 637.1661853362277,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 611.6164041129842,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 804.9149791446398,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 32.5275700560922,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2444.9595193305736,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2385.8939382402314,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4022.351786845192,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.25336285518320756,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 9.710640203774698,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 814050.1388888889,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.162672859996725,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 8115.141537931222,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 12172.97103692409,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3043695.575810185,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 40537.73422401733,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2567091.9097222225,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2417700,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3271107.7314814813,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 601067.8495115995,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 361400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 376725,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "15c754955cb2091a49e252c768e808d2953deadf",
          "message": "chore: release v1.3.3 (#777)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-18T21:51:17Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/15c754955cb2091a49e252c768e808d2953deadf"
        },
        "date": 1797667939414,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1422.5287423111286,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 900.0418621582896,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 938.3411330154152,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 717.309523353728,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.795664289583755,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3136.05618140839,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3195.9997295516505,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5760.524293923937,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3149003732384688,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.9892393897164125,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1164558.3957219252,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 19.429405595103233,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12378.986915963626,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17159.14162607363,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3326531.101190476,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62491.28047782688,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3791879.501488095,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3210300,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3759918.125,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 864294.2807539683,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 468600,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 485425,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797756273654,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1424.3558631195353,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 903.979838272007,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 939.8806975092631,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 717.5726098133375,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.84791220034095,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3140.652601731342,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3203.064630791472,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5764.789233659238,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3155747477503732,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.9916437828833295,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1187124.6527777778,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 19.469722224053356,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12368.208858204136,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17212.88588449736,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 4796852.274305556,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62814.23765584665,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 4172186.875,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3631175,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 4127163.3928571427,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 878851.0860484544,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 485550,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 531175,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797844530996,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1423.3612290054898,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 900.054615398987,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 943.3539877764129,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 720.0947506176798,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.60830679631601,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3135.2861371582717,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3200.123050611685,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5769.772364700865,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.315498858455919,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.994667341757173,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1161768.823158051,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 19.19708102051906,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12421.95685816483,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17203.90567475406,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3313019.6651785714,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62698.74265392432,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3842396.09375,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3200125,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3763480.0833333335,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 868364.6471088436,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 469075,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 478425,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797930816955,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 833.2703578537886,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 528.5539355813213,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 528.8029581372651,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 452.11983534702875,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 22.887036768717323,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1260.0190232968603,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1267.5584231808234,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2217.6576123189575,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.24028601035772823,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.25812888931446,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 587180.8114035088,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 11.313436427833636,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 7915.124083372299,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 10316.600525906633,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2212414.0286796535,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 37258.61650750502,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2204125.5612244895,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 1745825,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 2354980.6919642854,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 469176.1565371762,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 285050,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 294200,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1798016954627,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1423.7804300899172,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 899.7415101292576,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 939.6551855695288,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 719.7333006782783,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.68110495803319,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3131.035026372807,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3204.1072140376755,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5764.465884554396,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.31602419793355485,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.9943716597786985,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1165012.6622244716,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 19.475962760659023,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12428.624874387497,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17271.15873352804,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3344714.9553571427,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62711.501298498246,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3862464.0625,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3181525,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3722342.5,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 868393.2738095238,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 472925,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 508475,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5",
          "message": "chore: release v1.3.4 (#786)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-24T02:29:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5"
        },
        "date": 1798104565724,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1509.514077317876,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 889.1950636801998,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 915.5348195729305,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 719.886085405301,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 34.78279340409598,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3124.569800990873,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3243.4605207575287,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5732.814572109777,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3155127915425182,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.993250837839332,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1203633.3928571427,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 21.00164005406593,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 12543.802680478819,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 17854.844112228595,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3417751.488095238,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 62784.02069469652,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3855922.829861111,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 3203800,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3784488.3333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 870313.8954081633,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 467775,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 507300,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798190358835,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1310.477978755399,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 800.7794590474953,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 809.4123672842218,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1037.1432096814347,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 35.08410521563688,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3010.8156073790688,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3088.135527515573,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5102.378311926718,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.33119296492572703,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 13.861155597943768,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1096318.4523809524,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 23.34485962426215,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10986.044808272592,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 15469.791827575587,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3630405,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 49970.14805064944,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3474968.8333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2851100,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3869641.25,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 728214.296875,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 457150,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 463800,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798276238307,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1127.8536635859928,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 686.7208855952421,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 694.3924640286766,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 889.5847426231094,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 30.265787026555,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2589.6926605540525,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2656.6989714515958,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4394.297773142205,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2842115393860579,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 11.91322993993245,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 942555.5892857143,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 20.1250828152389,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 9382.102832904267,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 13272.471668907237,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3161920.9375,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 43268.14858815427,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2974538.611111111,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2478450,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3402155.641534392,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 633881.0161564626,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 398150,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 409750,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798363262348,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1328.0945210686898,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 806.7792252697162,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 814.8432893647052,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 1058.0218091567172,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 35.419118311659204,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 3064.4278699373126,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 3139.8527051964884,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 5190.691280632119,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.3377128331137452,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 14.116318932442805,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 1118059.3408613445,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 23.450695882848144,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 11074.056669051377,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 15689.973836459165,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3792203.095238095,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 50787.56052558287,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 3511011.4583333335,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2956825,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3950450.698412698,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 741370.6712962963,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 460350,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 487600,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798452864842,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1191.044695229562,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 728.4713089309947,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 742.8043850031852,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 904.1220353084918,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.125196713373175,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2295.504871119036,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2371.2093048225443,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4586.984655137743,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2751422997841789,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.7908230982071975,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 847331.9223484849,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.62238266500727,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10651.175487818138,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14811.160329313252,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2814008.888888889,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48460.038470748594,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2973949.25,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2436475,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3036626.597222222,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 680604.677960928,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 344900,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 361575,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798537961644,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 830.3184266547829,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 522.712104655295,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 534.2671417650249,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 441.50758225476324,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 22.39320480713578,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1234.3915918990801,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1282.2044319507163,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2290.296396724143,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.23599807704659398,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 10.12784072342177,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 582164.5985623782,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 12.042769294430688,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 7915.797014409625,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 10263.986302545534,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2534433.3441558443,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 36407.573846331245,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2248226.0515873013,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 1774625,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 2321325.4464285714,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 461151.1611560954,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 277375,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 293725,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798623495667,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1189.6030553179908,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 727.079963107826,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 741.6201120903361,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 938.8313022724521,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.127090916725997,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2306.6517944775464,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2349.482284579246,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4602.844578531112,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2748579656687108,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.788863178282253,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 848366.087962963,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.55795461222889,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10623.060516443704,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14658.393156636284,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2779044.513888889,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48535.451261143724,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2934286.3333333335,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2405325,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3061307.2916666665,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 681515.5421867227,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 344825,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 359325,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798710181534,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1195.3119106955642,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 731.4724042041012,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 746.1464558908306,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 958.3407850840194,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.121869031781873,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2279.505651235637,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2407.3160014481973,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4584.246927337224,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2749133493001056,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.791026777814268,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 853600.1838235294,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.59499781296185,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10650.15861918087,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14707.094738713411,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 2844412.060185185,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48632.320605537774,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2931801.75,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2436225,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3032080.972222222,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 681533.4764957265,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 347100,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 354875,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798797775527,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 783.986238603853,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 487.4478778805164,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 496.2632758105789,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 417.27788186449806,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 21.221535180047315,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 1170.6542681301034,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 1205.1494213933313,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 2144.136751439043,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.22321585027984453,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 9.572403636739063,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 545773.3217592593,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 11.323686753700873,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 7451.292999667903,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 9858.317655087594,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 1864680.5288461538,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 34405.16603072907,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2065231.5178571427,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 1510300,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 1939737.3511904764,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 434070.73170731706,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 264975,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 259525,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "605bc90bc2859b7e3d91edb063e5776536cc4a6b",
          "message": "build(deps): Bump the codeql-action group with 3 updates (#798)\n\nBumps the codeql-action group with 3 updates: [github/codeql-action/init](https://github.com/github/codeql-action), [github/codeql-action/analyze](https://github.com/github/codeql-action) and [github/codeql-action/upload-sarif](https://github.com/github/codeql-action).\n\n\nUpdates `github/codeql-action/init` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/analyze` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/upload-sarif` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\n---\nupdated-dependencies:\n- dependency-name: github/codeql-action/init\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/analyze\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/upload-sarif\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2027-01-01T18:25:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/605bc90bc2859b7e3d91edb063e5776536cc4a6b"
        },
        "date": 1798882038222,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "filter/eval_6_long_names",
            "value": 1186.116061678627,
            "unit": "ns"
          },
          {
            "name": "filter/eval_6_names",
            "value": 727.890994537029,
            "unit": "ns"
          },
          {
            "name": "filter/mark_6_names",
            "value": 746.4890100844152,
            "unit": "ns"
          },
          {
            "name": "metrics/process_list_300",
            "value": 932.8494133761269,
            "unit": "ns"
          },
          {
            "name": "name/fold_50_units",
            "value": 29.13206932561434,
            "unit": "ns"
          },
          {
            "name": "notify_parse/extended/64kib",
            "value": 2280.26588560217,
            "unit": "ns"
          },
          {
            "name": "notify_parse/full/64kib",
            "value": 2349.8381745165684,
            "unit": "ns"
          },
          {
            "name": "notify_parse/plain/64kib",
            "value": 4596.03194656058,
            "unit": "ns"
          },
          {
            "name": "perf/counters_event",
            "value": 0.2748047895538119,
            "unit": "ns"
          },
          {
            "name": "perf/milestone_record",
            "value": 4.767495248898374,
            "unit": "ns"
          },
          {
            "name": "reconcile/walk_unchanged_2000",
            "value": 840658.0853174604,
            "unit": "ns"
          },
          {
            "name": "reparse/classify_8",
            "value": 17.318333526106162,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_events_50_rules",
            "value": 10619.461180011927,
            "unit": "ns"
          },
          {
            "name": "rules/eval_6_long_events_50_rules",
            "value": 14623.196173351776,
            "unit": "ns"
          },
          {
            "name": "store/batch_insert_1000",
            "value": 3026108.541666667,
            "unit": "ns"
          },
          {
            "name": "store/intern_hit_1000",
            "value": 48569.92268605859,
            "unit": "ns"
          },
          {
            "name": "store/intern_miss_1000",
            "value": 2922745.2857142854,
            "unit": "ns"
          },
          {
            "name": "viewer/compact_scroll_frame_p95",
            "value": 2507875,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_build_12800",
            "value": 3015204.2708333335,
            "unit": "ns"
          },
          {
            "name": "viewer/folds_feed_200_on_12800",
            "value": 681826.3289835165,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p95",
            "value": 352400,
            "unit": "ns"
          },
          {
            "name": "viewer/scroll_frame_p99",
            "value": 366300,
            "unit": "ns"
          }
        ]
      }
    ],
    "kill soak (windows-11-vs2026-arm)": [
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
          "id": "d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3",
          "message": "test: record real traces, corpus and contracts (#287)\n\nCloses #270",
          "timestamp": "2026-11-02T09:37:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3"
        },
        "date": 1793612436464,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 255,
            "unit": "ms"
          }
        ]
      },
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
          "id": "4e36337144cb7c4bd3cec1cfab240129a21fdf4d",
          "message": "fix(engine): watch a lost root's remaining path (#312)\n\nPart of #277",
          "timestamp": "2026-11-03T09:23:44Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e36337144cb7c4bd3cec1cfab240129a21fdf4d"
        },
        "date": 1793699853519,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1111,
            "unit": "ms"
          }
        ]
      },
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
          "id": "37e470769e4d8524fec1b1a6b8362533a5c8c95d",
          "message": "test: exclude two sets of equivalent mutants (#332)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-04T10:53:12Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/37e470769e4d8524fec1b1a6b8362533a5c8c95d"
        },
        "date": 1793789979432,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 355,
            "unit": "ms"
          }
        ]
      },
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
          "id": "1fb32b54db3a63e72f95019ed223b13dad455660",
          "message": "feat(viewer): fall back to wgpu without OpenGL (#349)\n\nx64 starts with glow and starts again with wgpu/DX12 when\nglow cannot start. CI runs the fallback on hosted runners.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-05T09:06:53Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/1fb32b54db3a63e72f95019ed223b13dad455660"
        },
        "date": 1793871640327,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "6e0aabea38a937f64ceb8caee26fd64dd73befc4",
          "message": "fix: lockfile of the tracy features, close the viewer test (#364)\n\n* fix: commit the lockfile of the tracy features\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: close the viewer until none comes back\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: give the viewer tests steps to settle\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T09:21:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/6e0aabea38a937f64ceb8caee26fd64dd73befc4"
        },
        "date": 1793958020039,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 405,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c7872b7274bf760a92cf0cbc229a8042fc2fd794",
          "message": "fix: keep beta quiet about the unused mimalloc (#391)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T23:56:21Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c7872b7274bf760a92cf0cbc229a8042fc2fd794"
        },
        "date": 1794042043399,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 506,
            "unit": "ms"
          }
        ]
      },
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
          "id": "210dc68a8c850a46ffb2738b228407b4215d0b5a",
          "message": "feat(core): rule model and evaluator (#81) (#416)\n\n* feat(core): rule model and evaluator (#81)\n\n[[rule]] in settings.toml with validation, a zero-allocation evaluator\n(threshold in a window, cooldown, clock injected) and the placeholder\nsubstitution of the run-a-command action, one argument per placeholder.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(bench): name the rules budget like its bench\n\nbench-ab looks the budget row up by the bench name.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-08T01:07:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/210dc68a8c850a46ffb2738b228407b4215d0b5a"
        },
        "date": 1794129097385,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "cab1b6e58335300faf3b81bf0c297d4cbb03fb54",
          "message": "feat: viewer frame times over 1M rows (#84) (#431)\n\nAdd --viewer-probe-scroll: the viewer wheels its log in a real window\nand reports the app time per frame and the gaps between frames. The\nperf_driver test viewer_frames builds a 1M-row store and runs it,\nxtask perf --scenario viewer-frames turns it into the viewer.frame\nrows, and perf-baremetal.ps1 -Driver runs it on the owner PC.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T08:25:15Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/cab1b6e58335300faf3b81bf0c297d4cbb03fb54"
        },
        "date": 1794218356022,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 304,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794304985889,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 154,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794389870234,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 305,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794477616319,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "fea96fd1d7073920800ec805bb1962809b290430",
          "message": "chore: move to Rust 1.100 (#83) (#452)\n\n* chore: move to Rust 1.100 (#83)\n\nBump the toolchain, msrv and rust-version to 1.100.0. The new\ncargo::unused_dependencies lint replaces cargo-machete, which goes\nfrom CI and the crate metadata. Builds take only crate versions that\nare a week old (registry.global-min-publish-age).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* ci: warn only in the bench compile step (#83)\n\ncargo bench --no-run builds no test targets, so the dev-dependencies\nlook unused to the new cargo lint and the denied warning failed the\nlint job. The clippy steps build every target and still deny it.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T09:22:11Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/fea96fd1d7073920800ec805bb1962809b290430"
        },
        "date": 1794563829241,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "188cd92f031a68fb17a8e2370fab9a4d853d7791",
          "message": "test: UI Automation smoke of the viewer (#71) (#456)\n\n* test: UI Automation smoke of the viewer (#71)\n\nAdd a UI Automation client to peekbuddy-win (feature uia) and an\ne2e test that starts the viewer, finds its window by title and walks\nthe welcome screens and the log screen by control name: Next, Skip,\nCompact, Settings, then closes the window and expects status 0.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* style: sort the peekbuddy dev-dependencies\n\ncargo-sort wants peekbuddy-win after peekbuddy-testkit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: add the contract of the UI Automation client\n\ncheck-contracts wants a Contract section on a public type that\nimplements Drop.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T16:12:43Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/188cd92f031a68fb17a8e2370fab9a4d853d7791"
        },
        "date": 1794647311093,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "eb945265c259cfc66e0208346b4ee4cd1e5c4bbb",
          "message": "fix: find the last walk past a burst of rows (#475)\n\nThe live lookup read the newest finish row with one filtered page and\nignored its resume cursor, so after about 50k rows since the last walk\nit found none and skipped the deleted-path check. It now follows\nresume, starts at the walk's start row and reads the rows of cancelled\nwalks too. A nightly test overflows in the middle of a burst.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-15T09:26:42Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/eb945265c259cfc66e0208346b4ee4cd1e5c4bbb"
        },
        "date": 1794735573934,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "b94413233446ea8de2a729b605ebc6a98c9fece8",
          "message": "build(deps): Bump release-plz/action from 0.5.144 to 0.5.148 (#439)\n\nBumps [release-plz/action](https://github.com/release-plz/action) from 0.5.144 to 0.5.148.\n- [Release notes](https://github.com/release-plz/action/releases)\n- [Commits](https://github.com/release-plz/action/compare/8b5bf233ecb5779f63508db7cd050e948ee77cc2...66b324fd6c72d05d2a08568492ecdd62bfb8a62b)\n\n---\nupdated-dependencies:\n- dependency-name: release-plz/action\n  dependency-version: 0.5.148\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-16T07:39:36Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/b94413233446ea8de2a729b605ebc6a98c9fece8"
        },
        "date": 1794825674341,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 855,
            "unit": "ms"
          }
        ]
      },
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
          "id": "f08653f6a71669155ebf6eee1a875aa154b5943d",
          "message": "chore: prepare v1.0.0 (#496)\n\n* chore: prepare v1.0.0\n\nVersion 1.0.0, the CHANGELOG section with the known limitations.\nRelease smoke on a release build of main: 7 of 7 checks pass; no\nnetwork connection in a 10 minute run; nightly 43950461833 green.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore: name the release in every changelog group\n\nmarkdownlint MD024 rejects the same group heading in two releases.\nThe group headings carry their version, in the template and in the\n1.0.0 section, so every heading in the file is unique.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:20:46Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/f08653f6a71669155ebf6eee1a875aa154b5943d"
        },
        "date": 1794912901571,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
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
          "id": "22edfd7c71251f88f61ea679eaab09fbf60fcf23",
          "message": "ci: exclude the mutant that freezes the runner (#513)\n\nMutation shard 30 lost its runner with no log on slice 212 of the\nnightly of 2026-11-17 and slice 213 of 2026-11-18. Both slices hold\nsuspend.rs, and != for == on the owner of a thread makes\nsuspend_process suspend every thread of every other process, the\nrunner agent included. Listed with a comment like the other runaway\nmutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-18T09:13:40Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/22edfd7c71251f88f61ea679eaab09fbf60fcf23"
        },
        "date": 1795002173440,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "41ff7b00c387f20ea4409388abcb6a1202a85c83",
          "message": "test: pin the reconcile lookup of the live log (#527)\n\nThe lookup that finds where a walk reads the live rows from had 11\nmissed mutants (#365). Nine tests on a real store: the newest walk\nthat was not cancelled, a baseline, two roots (one inside the other),\nmore rows than a page, a callback that stops. Mutants on live_log.rs:\n37 caught, 0 missed; one equivalent mutant is excluded.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T10:13:14Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/41ff7b00c387f20ea4409388abcb6a1202a85c83"
        },
        "date": 1795084409653,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "4c76d6913ce690540eaedb3bd273ed9a6691a40c",
          "message": "fix: read live rows from the start time of a walk (#542)\n\nThe row that starts a walk is written after live rows of events\nthat came a moment later. The next walk read the live rows after\nits id and missed entries made after their directory was listed and\ndeleted in a gap (#535). It now reads from the newest row older than\nthe start time less 10 s.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T19:49:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4c76d6913ce690540eaedb3bd273ed9a6691a40c"
        },
        "date": 1795169630419,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 522,
            "unit": "ms"
          }
        ]
      },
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
          "id": "9675ba8dc8b3038b2e052706d79e93393c7ec2ce",
          "message": "test: show engine.log when the engine hangs (#568)\n\nThe second-engine test fails on the arm64 runner about one run in\nfour because the first engine is still running 10 s after the close.\nPut its engine.log in the failure so the next run shows where the\nshutdown stood.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T09:07:06Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9675ba8dc8b3038b2e052706d79e93393c7ec2ce"
        },
        "date": 1795257158744,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "bc942ff3d705b603a67294078be324271350c287",
          "message": "docs: defer the service mode and attribution (#577)\n\nADR 0018 gets an amendment: no service mode (#79) and no process\nattribution (#80) after v1.1.0. They would ship unsigned since #74 is\nnot planned, they add a SYSTEM pipe as the first privilege boundary,\nand no user asked. ADR 0012 notes #74; the viewer reference drops the\npromise of a process column.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T22:14:19Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/bc942ff3d705b603a67294078be324271350c287"
        },
        "date": 1795341475744,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795431481272,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 154,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795524074328,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795606286689,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795691131027,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 567,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795777444824,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 405,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795862430637,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 556,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1795948826563,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 304,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796039506222,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796155441252,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 103,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1109,
            "unit": "ms"
          }
        ]
      },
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
          "id": "9c91f0649f814f24fd5209000a4d272ac58692c3",
          "message": "perf: bound the Changes result and slim grid rows (#729)\n\nA diff keeps at most 100,000 lines of each kind, with the place of a\nline's path in 24 bytes; its counts are of everything. A grid row\nkeeps its path once unless the text had to be escaped. The memory\nbench uses long paths, fills the view and measures a diff.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T23:15:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9c91f0649f814f24fd5209000a4d272ac58692c3"
        },
        "date": 1796258590428,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c170516cdaf60669d8b1c7aa722f0a1008ddb49a",
          "message": "perf: fold small batches in the writer's group (#747)\n\nSince trickle commits wait 50 ms, the writer holds up to 64 batches of\none event each, every one in storage for 256 events (57 KB). The engine\nwent from 9.0 to 11.7 MB of private bytes under a steady load.\n\nA batch of at most 16 events is copied into the one before it in the\ngroup and its storage goes back to the pool.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T02:39:45Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c170516cdaf60669d8b1c7aa722f0a1008ddb49a"
        },
        "date": 1796354533254,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796468204962,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796553350958,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "2321f5d6741fe895dffe6f5a769cf208c3643a0a",
          "message": "ci: monthly Dependabot, drop the merge queue (#758)\n\nAuto-merge never completed here: auto-merge.yml enabled it with the\nbuilt-in token, which cannot add a pull request to a merge queue, so\nevery Dependabot PR waited until the owner queued it by hand (#753 and\n#754 sat green for three days). The owner removed the merge queue from\nthe main ruleset; this brings the repository in line.\n\n- rulesets/main.json: the merge_queue rule is gone, matching the live\n  ruleset. Required checks, linear history, squash-only and the\n  code-scanning rule are unchanged.\n- ci.yml, codeql.yml: the merge_group trigger had no other use.\n- dependabot.yml: all four ecosystems move from daily to monthly, with\n  the cooldowns unchanged. GitHub Actions and pre-commit bumps below a\n  major form one group each, so a group never reports as a major and\n  auto-merge.yml's rule still applies to it. cargo stays as it is: the\n  rule reads the previous version to hold back 0.x minor bumps, which a\n  group would hide.\n- dependency-policy.md and CONTRIBUTING.md state the new cadence and no\n  longer mention the merge group.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomM4wutSZAdZYAFHACu\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-07T10:59:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/2321f5d6741fe895dffe6f5a769cf208c3643a0a"
        },
        "date": 1796644517877,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796736484330,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 104,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796828723186,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 356,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796922180851,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797013495417,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 159,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797095094372,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 162,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797178371480,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 606,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797270064164,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 204,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797371537974,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 708,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797428296149,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 154,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797496602905,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 805,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797582637699,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "15c754955cb2091a49e252c768e808d2953deadf",
          "message": "chore: release v1.3.3 (#777)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-18T21:51:17Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/15c754955cb2091a49e252c768e808d2953deadf"
        },
        "date": 1797667549041,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797755029989,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 106,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797844143174,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 154,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797930524439,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1798016185550,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1560,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5",
          "message": "chore: release v1.3.4 (#786)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-24T02:29:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5"
        },
        "date": 1798103580365,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 608,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798189989177,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798275035768,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 404,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798362151967,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 556,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798451971916,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798537699540,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 656,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798623196260,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 154,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798709881548,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 355,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798797546311,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1514,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "605bc90bc2859b7e3d91edb063e5776536cc4a6b",
          "message": "build(deps): Bump the codeql-action group with 3 updates (#798)\n\nBumps the codeql-action group with 3 updates: [github/codeql-action/init](https://github.com/github/codeql-action), [github/codeql-action/analyze](https://github.com/github/codeql-action) and [github/codeql-action/upload-sarif](https://github.com/github/codeql-action).\n\n\nUpdates `github/codeql-action/init` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/analyze` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/upload-sarif` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\n---\nupdated-dependencies:\n- dependency-name: github/codeql-action/init\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/analyze\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/upload-sarif\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2027-01-01T18:25:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/605bc90bc2859b7e3d91edb063e5776536cc4a6b"
        },
        "date": 1798881713590,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 53,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1460,
            "unit": "ms"
          }
        ]
      }
    ],
    "kill soak (windows-2025)": [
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
          "id": "d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3",
          "message": "test: record real traces, corpus and contracts (#287)\n\nCloses #270",
          "timestamp": "2026-11-02T09:37:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/d10cfdc4c1f9c66139f6ca0f2d8650f0045ee4b3"
        },
        "date": 1793612768552,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 353,
            "unit": "ms"
          }
        ]
      },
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
          "id": "4e36337144cb7c4bd3cec1cfab240129a21fdf4d",
          "message": "fix(engine): watch a lost root's remaining path (#312)\n\nPart of #277",
          "timestamp": "2026-11-03T09:23:44Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e36337144cb7c4bd3cec1cfab240129a21fdf4d"
        },
        "date": 1793699466856,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 555,
            "unit": "ms"
          }
        ]
      },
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
          "id": "4e8f1ad0cffccf28d49a35b70acbc63c732d39b6",
          "message": "test(store): pin the log size and the pragmas (#334)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-04T10:59:55Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e8f1ad0cffccf28d49a35b70acbc63c732d39b6"
        },
        "date": 1793790253099,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "1fb32b54db3a63e72f95019ed223b13dad455660",
          "message": "feat(viewer): fall back to wgpu without OpenGL (#349)\n\nx64 starts with glow and starts again with wgpu/DX12 when\nglow cannot start. CI runs the fallback on hosted runners.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-05T09:06:53Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/1fb32b54db3a63e72f95019ed223b13dad455660"
        },
        "date": 1793871577924,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "6e0aabea38a937f64ceb8caee26fd64dd73befc4",
          "message": "fix: lockfile of the tracy features, close the viewer test (#364)\n\n* fix: commit the lockfile of the tracy features\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: close the viewer until none comes back\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: give the viewer tests steps to settle\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T09:21:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/6e0aabea38a937f64ceb8caee26fd64dd73befc4"
        },
        "date": 1793957804208,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c7872b7274bf760a92cf0cbc229a8042fc2fd794",
          "message": "fix: keep beta quiet about the unused mimalloc (#391)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T23:56:21Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c7872b7274bf760a92cf0cbc229a8042fc2fd794"
        },
        "date": 1794041828099,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "210dc68a8c850a46ffb2738b228407b4215d0b5a",
          "message": "feat(core): rule model and evaluator (#81) (#416)\n\n* feat(core): rule model and evaluator (#81)\n\n[[rule]] in settings.toml with validation, a zero-allocation evaluator\n(threshold in a window, cooldown, clock injected) and the placeholder\nsubstitution of the run-a-command action, one argument per placeholder.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(bench): name the rules budget like its bench\n\nbench-ab looks the budget row up by the bench name.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-08T01:07:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/210dc68a8c850a46ffb2738b228407b4215d0b5a"
        },
        "date": 1794129013992,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 202,
            "unit": "ms"
          }
        ]
      },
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
          "id": "cab1b6e58335300faf3b81bf0c297d4cbb03fb54",
          "message": "feat: viewer frame times over 1M rows (#84) (#431)\n\nAdd --viewer-probe-scroll: the viewer wheels its log in a real window\nand reports the app time per frame and the gaps between frames. The\nperf_driver test viewer_frames builds a 1M-row store and runs it,\nxtask perf --scenario viewer-frames turns it into the viewer.frame\nrows, and perf-baremetal.ps1 -Driver runs it on the owner PC.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T08:25:15Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/cab1b6e58335300faf3b81bf0c297d4cbb03fb54"
        },
        "date": 1794218363327,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794304932717,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794389818049,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 857,
            "unit": "ms"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794477647953,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 254,
            "unit": "ms"
          }
        ]
      },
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
          "id": "fea96fd1d7073920800ec805bb1962809b290430",
          "message": "chore: move to Rust 1.100 (#83) (#452)\n\n* chore: move to Rust 1.100 (#83)\n\nBump the toolchain, msrv and rust-version to 1.100.0. The new\ncargo::unused_dependencies lint replaces cargo-machete, which goes\nfrom CI and the crate metadata. Builds take only crate versions that\nare a week old (registry.global-min-publish-age).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* ci: warn only in the bench compile step (#83)\n\ncargo bench --no-run builds no test targets, so the dev-dependencies\nlook unused to the new cargo lint and the denied warning failed the\nlint job. The clippy steps build every target and still deny it.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T09:22:11Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/fea96fd1d7073920800ec805bb1962809b290430"
        },
        "date": 1794563944774,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 807,
            "unit": "ms"
          }
        ]
      },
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
          "id": "188cd92f031a68fb17a8e2370fab9a4d853d7791",
          "message": "test: UI Automation smoke of the viewer (#71) (#456)\n\n* test: UI Automation smoke of the viewer (#71)\n\nAdd a UI Automation client to peekbuddy-win (feature uia) and an\ne2e test that starts the viewer, finds its window by title and walks\nthe welcome screens and the log screen by control name: Next, Skip,\nCompact, Settings, then closes the window and expects status 0.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* style: sort the peekbuddy dev-dependencies\n\ncargo-sort wants peekbuddy-win after peekbuddy-testkit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: add the contract of the UI Automation client\n\ncheck-contracts wants a Contract section on a public type that\nimplements Drop.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T16:12:43Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/188cd92f031a68fb17a8e2370fab9a4d853d7791"
        },
        "date": 1794647267334,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "42fc59e8d8fb2a8535011761da7b84b704c312fa",
          "message": "test: check that PeekBuddy makes no network call (#472)\n\n* test: check that PeekBuddy makes no network call\n\ncheck-release now fails when the exe names a network library, and\nscripts/owner/no-network.ps1 watches the sockets of a real run of\nthe engine and the viewer for ten minutes. Both back the v1 promise.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix: write the NULs of a test literal as escapes\n\nThe test string held real NUL bytes, which editorconfig-checker read\nas a binary file. Spell them as backslash zero.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-14T21:54:41Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/42fc59e8d8fb2a8535011761da7b84b704c312fa"
        },
        "date": 1794735514435,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 404,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "b94413233446ea8de2a729b605ebc6a98c9fece8",
          "message": "build(deps): Bump release-plz/action from 0.5.144 to 0.5.148 (#439)\n\nBumps [release-plz/action](https://github.com/release-plz/action) from 0.5.144 to 0.5.148.\n- [Release notes](https://github.com/release-plz/action/releases)\n- [Commits](https://github.com/release-plz/action/compare/8b5bf233ecb5779f63508db7cd050e948ee77cc2...66b324fd6c72d05d2a08568492ecdd62bfb8a62b)\n\n---\nupdated-dependencies:\n- dependency-name: release-plz/action\n  dependency-version: 0.5.148\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-16T07:39:36Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/b94413233446ea8de2a729b605ebc6a98c9fece8"
        },
        "date": 1794825701409,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 305,
            "unit": "ms"
          }
        ]
      },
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
          "id": "f08653f6a71669155ebf6eee1a875aa154b5943d",
          "message": "chore: prepare v1.0.0 (#496)\n\n* chore: prepare v1.0.0\n\nVersion 1.0.0, the CHANGELOG section with the known limitations.\nRelease smoke on a release build of main: 7 of 7 checks pass; no\nnetwork connection in a 10 minute run; nightly 43950461833 green.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore: name the release in every changelog group\n\nmarkdownlint MD024 rejects the same group heading in two releases.\nThe group headings carry their version, in the template and in the\n1.0.0 section, so every heading in the file is unique.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:20:46Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/f08653f6a71669155ebf6eee1a875aa154b5943d"
        },
        "date": 1794912904953,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 303,
            "unit": "ms"
          }
        ]
      },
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
          "id": "22edfd7c71251f88f61ea679eaab09fbf60fcf23",
          "message": "ci: exclude the mutant that freezes the runner (#513)\n\nMutation shard 30 lost its runner with no log on slice 212 of the\nnightly of 2026-11-17 and slice 213 of 2026-11-18. Both slices hold\nsuspend.rs, and != for == on the owner of a thread makes\nsuspend_process suspend every thread of every other process, the\nrunner agent included. Listed with a comment like the other runaway\nmutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-18T09:13:40Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/22edfd7c71251f88f61ea679eaab09fbf60fcf23"
        },
        "date": 1795002093978,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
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
          "id": "41ff7b00c387f20ea4409388abcb6a1202a85c83",
          "message": "test: pin the reconcile lookup of the live log (#527)\n\nThe lookup that finds where a walk reads the live rows from had 11\nmissed mutants (#365). Nine tests on a real store: the newest walk\nthat was not cancelled, a baseline, two roots (one inside the other),\nmore rows than a page, a callback that stops. Mutants on live_log.rs:\n37 caught, 0 missed; one equivalent mutant is excluded.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T10:13:14Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/41ff7b00c387f20ea4409388abcb6a1202a85c83"
        },
        "date": 1795084423937,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "4c76d6913ce690540eaedb3bd273ed9a6691a40c",
          "message": "fix: read live rows from the start time of a walk (#542)\n\nThe row that starts a walk is written after live rows of events\nthat came a moment later. The next walk read the live rows after\nits id and missed entries made after their directory was listed and\ndeleted in a gap (#535). It now reads from the newest row older than\nthe start time less 10 s.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T19:49:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4c76d6913ce690540eaedb3bd273ed9a6691a40c"
        },
        "date": 1795169611098,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "9675ba8dc8b3038b2e052706d79e93393c7ec2ce",
          "message": "test: show engine.log when the engine hangs (#568)\n\nThe second-engine test fails on the arm64 runner about one run in\nfour because the first engine is still running 10 s after the close.\nPut its engine.log in the failure so the next run shows where the\nshutdown stood.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T09:07:06Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9675ba8dc8b3038b2e052706d79e93393c7ec2ce"
        },
        "date": 1795257130134,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 202,
            "unit": "ms"
          }
        ]
      },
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
          "id": "bc942ff3d705b603a67294078be324271350c287",
          "message": "docs: defer the service mode and attribution (#577)\n\nADR 0018 gets an amendment: no service mode (#79) and no process\nattribution (#80) after v1.1.0. They would ship unsigned since #74 is\nnot planned, they add a SYSTEM pipe as the first privilege boundary,\nand no user asked. ADR 0012 notes #74; the viewer reference drops the\npromise of a process column.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T22:14:19Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/bc942ff3d705b603a67294078be324271350c287"
        },
        "date": 1795341498152,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795431501529,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795524136307,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 303,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795606311312,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 667,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795691166118,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 706,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795777433589,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 404,
            "unit": "ms"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795862376046,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1795948821084,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 807,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796039803472,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 3783,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796157001914,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 102,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 354,
            "unit": "ms"
          }
        ]
      },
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
          "id": "9c91f0649f814f24fd5209000a4d272ac58692c3",
          "message": "perf: bound the Changes result and slim grid rows (#729)\n\nA diff keeps at most 100,000 lines of each kind, with the place of a\nline's path in 24 bytes; its counts are of everything. A grid row\nkeeps its path once unless the text had to be escaped. The memory\nbench uses long paths, fills the view and measures a diff.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T23:15:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9c91f0649f814f24fd5209000a4d272ac58692c3"
        },
        "date": 1796258635237,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c170516cdaf60669d8b1c7aa722f0a1008ddb49a",
          "message": "perf: fold small batches in the writer's group (#747)\n\nSince trickle commits wait 50 ms, the writer holds up to 64 batches of\none event each, every one in storage for 256 events (57 KB). The engine\nwent from 9.0 to 11.7 MB of private bytes under a steady load.\n\nA batch of at most 16 events is copied into the one before it in the\ngroup and its storage goes back to the pool.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T02:39:45Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c170516cdaf60669d8b1c7aa722f0a1008ddb49a"
        },
        "date": 1796354598393,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 311,
            "unit": "ms"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796468238890,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796553383317,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 4033,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "71e2da02bc2d5dddeead0d992c6930a2cff0c5ec",
          "message": "build(deps): Bump rstest from 0.29.0 to 0.29.1 in the cargo-patch group (#760)\n\nBumps the cargo-patch group with 1 update: [rstest](https://github.com/la10736/rstest).\n\n\nUpdates `rstest` from 0.29.0 to 0.29.1\n- [Release notes](https://github.com/la10736/rstest/releases)\n- [Changelog](https://github.com/la10736/rstest/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/la10736/rstest/compare/v0.29.0...v0.29.1)\n\n---\nupdated-dependencies:\n- dependency-name: rstest\n  dependency-version: 0.29.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T12:11:46Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/71e2da02bc2d5dddeead0d992c6930a2cff0c5ec"
        },
        "date": 1796646373328,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796736489682,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 1262,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796828747825,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796922184965,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797013830996,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797095081337,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797178421189,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 120,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797270000770,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797371558947,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797428278228,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 152,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797496671264,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 454,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797582649451,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 202,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "15c754955cb2091a49e252c768e808d2953deadf",
          "message": "chore: release v1.3.3 (#777)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-18T21:51:17Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/15c754955cb2091a49e252c768e808d2953deadf"
        },
        "date": 1797667475673,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797755034341,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 3781,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797844103920,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 755,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797930566244,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1798016591387,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 253,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5",
          "message": "chore: release v1.3.4 (#786)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-24T02:29:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5"
        },
        "date": 1798103608996,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798190028228,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798275073075,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 153,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798362191596,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 203,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798451930706,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 51,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798537705407,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 103,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798623214765,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 454,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798709886247,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 354,
            "unit": "ms"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798797542310,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "605bc90bc2859b7e3d91edb063e5776536cc4a6b",
          "message": "build(deps): Bump the codeql-action group with 3 updates (#798)\n\nBumps the codeql-action group with 3 updates: [github/codeql-action/init](https://github.com/github/codeql-action), [github/codeql-action/analyze](https://github.com/github/codeql-action) and [github/codeql-action/upload-sarif](https://github.com/github/codeql-action).\n\n\nUpdates `github/codeql-action/init` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/analyze` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/upload-sarif` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\n---\nupdated-dependencies:\n- dependency-name: github/codeql-action/init\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/analyze\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/upload-sarif\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2027-01-01T18:25:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/605bc90bc2859b7e3d91edb063e5776536cc4a6b"
        },
        "date": 1798881719858,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "durability.restart_to_ready.p50",
            "value": 52,
            "unit": "ms"
          },
          {
            "name": "durability.restart_to_ready.max",
            "value": 102,
            "unit": "ms"
          }
        ]
      }
    ],
    "query benches (windows-2025)": [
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
          "id": "4e36337144cb7c4bd3cec1cfab240129a21fdf4d",
          "message": "fix(engine): watch a lost root's remaining path (#312)\n\nPart of #277",
          "timestamp": "2026-11-03T09:23:44Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e36337144cb7c4bd3cec1cfab240129a21fdf4d"
        },
        "date": 1793699580891,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 7140763.162393162,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 33005336.458333336,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2383613.325358852,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3712569300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10191823.888888888,
            "unit": "ns"
          }
        ]
      },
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
          "id": "4e8f1ad0cffccf28d49a35b70acbc63c732d39b6",
          "message": "test(store): pin the log size and the pragmas (#334)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-04T10:59:55Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4e8f1ad0cffccf28d49a35b70acbc63c732d39b6"
        },
        "date": 1793793284192,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 6733415.384615384,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 30689323.333333336,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2303329.333333333,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3555078950,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9230259.523809522,
            "unit": "ns"
          }
        ]
      },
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
          "id": "1fb32b54db3a63e72f95019ed223b13dad455660",
          "message": "feat(viewer): fall back to wgpu without OpenGL (#349)\n\nx64 starts with glow and starts again with wgpu/DX12 when\nglow cannot start. CI runs the fallback on hosted runners.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-05T09:06:53Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/1fb32b54db3a63e72f95019ed223b13dad455660"
        },
        "date": 1793871551933,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 5970631.851851853,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 19668742.013888888,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1300193.2291666665,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2045140550,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6073766.785714285,
            "unit": "ns"
          }
        ]
      },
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
          "id": "6e0aabea38a937f64ceb8caee26fd64dd73befc4",
          "message": "fix: lockfile of the tracy features, close the viewer test (#364)\n\n* fix: commit the lockfile of the tracy features\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: close the viewer until none comes back\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: give the viewer tests steps to settle\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T09:21:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/6e0aabea38a937f64ceb8caee26fd64dd73befc4"
        },
        "date": 1793963069195,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 6805420.68452381,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 35932394.44444445,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2354371.5,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3675438000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9532334.210526317,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c7872b7274bf760a92cf0cbc229a8042fc2fd794",
          "message": "fix: keep beta quiet about the unused mimalloc (#391)\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-06T23:56:21Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c7872b7274bf760a92cf0cbc229a8042fc2fd794"
        },
        "date": 1794042026068,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 6679149.149659865,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 32043315.128205128,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2362695.757575758,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3525181200,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9223110.016835017,
            "unit": "ns"
          }
        ]
      },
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
          "id": "210dc68a8c850a46ffb2738b228407b4215d0b5a",
          "message": "feat(core): rule model and evaluator (#81) (#416)\n\n* feat(core): rule model and evaluator (#81)\n\n[[rule]] in settings.toml with validation, a zero-allocation evaluator\n(threshold in a window, cooldown, clock injected) and the placeholder\nsubstitution of the run-a-command action, one argument per placeholder.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(bench): name the rules budget like its bench\n\nbench-ab looks the budget row up by the bench name.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-08T01:07:50Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/210dc68a8c850a46ffb2738b228407b4215d0b5a"
        },
        "date": 1794129079344,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.filtered_first_1m",
            "value": 6028164.047619048,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 20218992.112299465,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1285963.7626262626,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2128864900,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6026490.333333334,
            "unit": "ns"
          }
        ]
      },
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
          "id": "cab1b6e58335300faf3b81bf0c297d4cbb03fb54",
          "message": "feat: viewer frame times over 1M rows (#84) (#431)\n\nAdd --viewer-probe-scroll: the viewer wheels its log in a real window\nand reports the app time per frame and the gaps between frames. The\nperf_driver test viewer_frames builds a 1M-row store and runs it,\nxtask perf --scenario viewer-frames turns it into the viewer.frame\nrows, and perf-baremetal.ps1 -Driver runs it on the owner PC.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T08:25:15Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/cab1b6e58335300faf3b81bf0c297d4cbb03fb54"
        },
        "date": 1794218541948,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1586226150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6636786.30952381,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31177619.11764706,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2316786.9444444445,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3468794900,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9170511.666666668,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794305209536,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1684680700,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6751202.678571428,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 37441395.39473684,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2804837.7314814813,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3451822950,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9602113.888888888,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794390036871,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1969566100,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 7149235.225885225,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 32584204.385964915,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2108053.856749311,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3760890350,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9959849.264705881,
            "unit": "ns"
          }
        ]
      },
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
          "id": "433163889d3a3019beb307566843cb941a742fd4",
          "message": "test: examine viewer timeline and worker mutants (#441)\n\nTake timeline.rs and worker.rs off the mutants exclude list. A full\nlocal run gave 14 missed of 195 judged (93 %), the survivors being\nequivalent boundary mutants and the tracy-only plot value, which is\nexcluded by name.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-09T22:58:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/433163889d3a3019beb307566843cb941a742fd4"
        },
        "date": 1794477827252,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1843076450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6682511.30952381,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 33760361.554621845,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2338684.9523809524,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3549249300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9621817.222222222,
            "unit": "ns"
          }
        ]
      },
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
          "id": "fea96fd1d7073920800ec805bb1962809b290430",
          "message": "chore: move to Rust 1.100 (#83) (#452)\n\n* chore: move to Rust 1.100 (#83)\n\nBump the toolchain, msrv and rust-version to 1.100.0. The new\ncargo::unused_dependencies lint replaces cargo-machete, which goes\nfrom CI and the crate metadata. Builds take only crate versions that\nare a week old (registry.global-min-publish-age).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* ci: warn only in the bench compile step (#83)\n\ncargo bench --no-run builds no test targets, so the dev-dependencies\nlook unused to the new cargo lint and the denied warning failed the\nlint job. The clippy steps build every target and still deny it.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T09:22:11Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/fea96fd1d7073920800ec805bb1962809b290430"
        },
        "date": 1794563977237,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1800687200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6873229.761904762,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 30673142.410714284,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2381315.4545454546,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3505074250,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9214184.31372549,
            "unit": "ns"
          }
        ]
      },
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
          "id": "188cd92f031a68fb17a8e2370fab9a4d853d7791",
          "message": "test: UI Automation smoke of the viewer (#71) (#456)\n\n* test: UI Automation smoke of the viewer (#71)\n\nAdd a UI Automation client to peekbuddy-win (feature uia) and an\ne2e test that starts the viewer, finds its window by title and walks\nthe welcome screens and the log screen by control name: Next, Skip,\nCompact, Settings, then closes the window and expects status 0.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* style: sort the peekbuddy dev-dependencies\n\ncargo-sort wants peekbuddy-win after peekbuddy-testkit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: add the contract of the UI Automation client\n\ncheck-contracts wants a Contract section on a public type that\nimplements Drop.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-13T16:12:43Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/188cd92f031a68fb17a8e2370fab9a4d853d7791"
        },
        "date": 1794647533020,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1641438800,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6629568.75,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 35292744.03409091,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2634658.67003367,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3623197600,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10494990.68627451,
            "unit": "ns"
          }
        ]
      },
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
          "id": "eb945265c259cfc66e0208346b4ee4cd1e5c4bbb",
          "message": "fix: find the last walk past a burst of rows (#475)\n\nThe live lookup read the newest finish row with one filtered page and\nignored its resume cursor, so after about 50k rows since the last walk\nit found none and skipped the deleted-path check. It now follows\nresume, starts at the walk's start row and reads the rows of cancelled\nwalks too. A nightly test overflows in the middle of a burst.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-15T09:26:42Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/eb945265c259cfc66e0208346b4ee4cd1e5c4bbb"
        },
        "date": 1794735824202,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1879571800,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 7286211.805555556,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 33401931.81818182,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2399148.083333333,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3739662300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10452612.121212121,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "b94413233446ea8de2a729b605ebc6a98c9fece8",
          "message": "build(deps): Bump release-plz/action from 0.5.144 to 0.5.148 (#439)\n\nBumps [release-plz/action](https://github.com/release-plz/action) from 0.5.144 to 0.5.148.\n- [Release notes](https://github.com/release-plz/action/releases)\n- [Commits](https://github.com/release-plz/action/compare/8b5bf233ecb5779f63508db7cd050e948ee77cc2...66b324fd6c72d05d2a08568492ecdd62bfb8a62b)\n\n---\nupdated-dependencies:\n- dependency-name: release-plz/action\n  dependency-version: 0.5.148\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-16T07:39:36Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/b94413233446ea8de2a729b605ebc6a98c9fece8"
        },
        "date": 1794825854295,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1595682100,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6613766.666666667,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31501716.42857143,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2282187.5588235296,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3451382350,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9166536.458333332,
            "unit": "ns"
          }
        ]
      },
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
          "id": "f08653f6a71669155ebf6eee1a875aa154b5943d",
          "message": "chore: prepare v1.0.0 (#496)\n\n* chore: prepare v1.0.0\n\nVersion 1.0.0, the CHANGELOG section with the known limitations.\nRelease smoke on a release build of main: 7 of 7 checks pass; no\nnetwork connection in a 10 minute run; nightly 43950461833 green.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore: name the release in every changelog group\n\nmarkdownlint MD024 rejects the same group heading in two releases.\nThe group headings carry their version, in the template and in the\n1.0.0 section, so every heading in the file is unique.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-17T10:20:46Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/f08653f6a71669155ebf6eee1a875aa154b5943d"
        },
        "date": 1794913085279,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1693293650,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 6698844.196428571,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31164546.153846152,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2312524.166666667,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 3587896400,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9961154.678362574,
            "unit": "ns"
          }
        ]
      },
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
          "id": "22edfd7c71251f88f61ea679eaab09fbf60fcf23",
          "message": "ci: exclude the mutant that freezes the runner (#513)\n\nMutation shard 30 lost its runner with no log on slice 212 of the\nnightly of 2026-11-17 and slice 213 of 2026-11-18. Both slices hold\nsuspend.rs, and != for == on the owner of a thread makes\nsuspend_process suspend every thread of every other process, the\nrunner agent included. Listed with a comment like the other runaway\nmutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-18T09:13:40Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/22edfd7c71251f88f61ea679eaab09fbf60fcf23"
        },
        "date": 1795002247883,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1434674350,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5035228.50877193,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23879902.631578945,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1608376.875,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2639379500,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 7116749.107142857,
            "unit": "ns"
          }
        ]
      },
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
          "id": "41ff7b00c387f20ea4409388abcb6a1202a85c83",
          "message": "test: pin the reconcile lookup of the live log (#527)\n\nThe lookup that finds where a walk reads the live rows from had 11\nmissed mutants (#365). Nine tests on a real store: the newest walk\nthat was not cancelled, a baseline, two roots (one inside the other),\nmore rows than a page, a callback that stops. Mutants on live_log.rs:\n37 caught, 0 missed; one equivalent mutant is excluded.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T10:13:14Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/41ff7b00c387f20ea4409388abcb6a1202a85c83"
        },
        "date": 1795084736141,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1525956200,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4028584850,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5257887.962962963,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 27132016.729323305,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1678270.393668831,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2860377850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8021576.666666666,
            "unit": "ns"
          }
        ]
      },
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
          "id": "4c76d6913ce690540eaedb3bd273ed9a6691a40c",
          "message": "fix: read live rows from the start time of a walk (#542)\n\nThe row that starts a walk is written after live rows of events\nthat came a moment later. The next walk read the live rows after\nits id and missed entries made after their directory was listed and\ndeleted in a gap (#535). It now reads from the newest row older than\nthe start time less 10 s.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-19T19:49:03Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/4c76d6913ce690540eaedb3bd273ed9a6691a40c"
        },
        "date": 1795169654002,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1046565300,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2779506950,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5651106.339285715,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18741671.719457015,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1200794.5244690673,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1956777750,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5217808.333333334,
            "unit": "ns"
          }
        ]
      },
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
          "id": "9675ba8dc8b3038b2e052706d79e93393c7ec2ce",
          "message": "test: show engine.log when the engine hangs (#568)\n\nThe second-engine test fails on the arm64 runner about one run in\nfour because the first engine is still running 10 s after the close.\nPut its engine.log in the failure so the next run shows where the\nshutdown stood.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T09:07:06Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9675ba8dc8b3038b2e052706d79e93393c7ec2ce"
        },
        "date": 1795257404548,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 2113164550,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3636696650,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5892375.208333334,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 37551073.20261438,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1902262.2727272727,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2698976500,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10432047.542735044,
            "unit": "ns"
          }
        ]
      },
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
          "id": "bc942ff3d705b603a67294078be324271350c287",
          "message": "docs: defer the service mode and attribution (#577)\n\nADR 0018 gets an amendment: no service mode (#79) and no process\nattribution (#80) after v1.1.0. They would ship unsigned since #74 is\nnot planned, they add a SYSTEM pipe as the first privilege boundary,\nand no user asked. ADR 0012 notes #74; the viewer reference drops the\npromise of a process column.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-21T22:14:19Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/bc942ff3d705b603a67294078be324271350c287"
        },
        "date": 1795341612212,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1479900700,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2887412350,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5217795.833333334,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 25310478.333333336,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1506937.9166666665,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1960794000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 7135877.859477124,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795431700896,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1571318150,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3453579450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5176196.296296297,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31279782.5,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2217266.7464114833,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2662570550,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9362357.142857142,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795524340294,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1846030400,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3773006100,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5349644.117647059,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 37165918.65079366,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2557546.2280701753,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2881575700,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10235227.267156862,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795606522159,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1883484400,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3820625900,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5365531.092436975,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 32197205.35714286,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2185572.510822511,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2757022550,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9200917.676767677,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795691291893,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1744350500,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3297449200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5918403.541666666,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 28837808.333333336,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1743023.888888889,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2138072450,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8257783.014354067,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795777491497,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1229526900,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2616015000,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5290167.769607843,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 21600526.875,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1189682.6315789474,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1499009350,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6488605.208333334,
            "unit": "ns"
          }
        ]
      },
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
          "id": "24558351bf7f4762844f3e131f80877de8793ff3",
          "message": "feat(viewer): hash a row's file on demand (#591)\n\n* feat(viewer): hash a row's file on demand\n\nThe details pane gets a button for the SHA-256 of the file now (#85):\nthe file at the row's path is read on its own thread, 64 KiB at a\ntime, cancellable, with every share mode, through the system's\nSHA-256. A cloud placeholder is not read, so a hash never downloads a\nfile.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test: compare the hashed path as text\n\nOff Windows a backslash is no path separator, so Path::ends_with\nnever matched the file name on the Linux job.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-22T22:36:22Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/24558351bf7f4762844f3e131f80877de8793ff3"
        },
        "date": 1795862609028,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1630308250,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3526003150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5217379.62962963,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31503997.20394737,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2164820.3327922076,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2770667900,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9374326.666666668,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1795949052342,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1665828400,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3600688150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5235741.388888889,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 31851011.00478469,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2184201.212121212,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2715114500,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 10461055.357142858,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796039748783,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1774297000,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4289967300,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5761704.131652661,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 32001931.25,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2149638.041958042,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2833879750,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9589972.222222224,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "ed3772cc57f604995388008a6de85b58a6f0e2df",
          "message": "chore: release v1.2.0 (#610)\n\n* chore: release v1.2.0\n\n* docs: complete the v1.2.0 release notes\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-28T17:52:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/ed3772cc57f604995388008a6de85b58a6f0e2df"
        },
        "date": 1796159961797,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.changes_since_1m",
            "value": 1368627450,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2801553850,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5105154.563492063,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23771434.92063492,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1480525.223214286,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1787948250,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6889212.5,
            "unit": "ns"
          }
        ]
      },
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
          "id": "9c91f0649f814f24fd5209000a4d272ac58692c3",
          "message": "perf: bound the Changes result and slim grid rows (#729)\n\nA diff keeps at most 100,000 lines of each kind, with the place of a\nline's path in 24 bytes; its counts are of everything. A grid row\nkeeps its path once unless the text had to be escaped. The memory\nbench uses long paths, fills the view and measures a diff.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T23:15:54Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/9c91f0649f814f24fd5209000a4d272ac58692c3"
        },
        "date": 1796259030039,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5936125,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1395936300,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2999195000,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 4018597150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5328409.837962963,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6239971.111111111,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 20141098.333333336,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 12230810,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 743735000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 79182862.5,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 366396050,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1386705.875,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2094278.2608695652,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 801908050,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1341286.559139785,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5715122.222222222,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1604696.4957264957,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1659912.2962962962,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1489317.7419354839,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1288297250,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 954475400,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6960508.035714285,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 283424975,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1388029.7083333335,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2070373.9130434783,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c170516cdaf60669d8b1c7aa722f0a1008ddb49a",
          "message": "perf: fold small batches in the writer's group (#747)\n\nSince trickle commits wait 50 ms, the writer holds up to 64 batches of\none event each, every one in storage for 256 events (57 KB). The engine\nwent from 9.0 to 11.7 MB of private bytes under a steady load.\n\nA batch of at most 16 events is copied into the one before it in the\ngroup and its storage goes back to the pool.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T02:39:45Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c170516cdaf60669d8b1c7aa722f0a1008ddb49a"
        },
        "date": 1796355178200,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6369268.75,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1569412100,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 475157100,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 511310000,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6255713.333333334,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 775456800,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3530928300,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3653512900,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5671008.203125,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6945311.8367346935,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23841542.5,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15447612.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1132709950,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 118810627.5,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 600268050,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1954617.391304348,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 3328476.666666667,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1168425500,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1951700,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6138943.75,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2122028.512396694,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2176697.1291866032,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2175267.3913043477,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1942549450,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1282150250,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8332911.2794612795,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 434726050,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2272557.1428571427,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 3195253.571428572,
            "unit": "ns"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796468695821,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5776722.222222222,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1216791000,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 279663000,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 339899325,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3583150.472222222,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 486047800,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2650050200,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2762125950,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 4800220.175438596,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5581998.235294118,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 15269583.92857143,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 9927600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 739974100,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 69934775,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 265642925,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1026654.1666666667,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1694572.7613689639,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 588714100,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1071587.6697530863,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5318250,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1193561.994949495,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1188939.3540669857,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1206988.802373007,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1150349700,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 850733300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5183781.666666666,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 223785066.6666667,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1088381.1458333335,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1764828.4461152882,
            "unit": "ns"
          }
        ]
      },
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
          "id": "0b3c4744f9ac531df6288fac67adbf4ce672c097",
          "message": "test: fix two failures of the nightly (#751)\n\nThe zero-loss replay kept a renamed-from whose renamed-to fell into an\noverflow, so the name stayed in its tree. The engine counts such a name\nas gone: so does the replay now, when the reconcile starts.\n\nA test pins every part of the name estimate of the USN scope, which\nmissed ten mutants.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T07:34:51Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/0b3c4744f9ac531df6288fac67adbf4ce672c097"
        },
        "date": 1796553865143,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5949061.111111111,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1314655200,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 323882175,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 365753175,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4593510,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 568011700,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2768629950,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2822818100,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5502517.973856209,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5664935.9375,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18330402.904040404,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 12770100,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 680682050,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 73347800,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 351564300,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1319000.7692307692,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1996022.9166666667,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 720063400,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1325837.25,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5458025,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1467753.3854166665,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1504618.1136877828,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1482631.8695428865,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1386546800,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 912786950,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6199019.107142857,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 273192025,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1374963.345410628,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2050591.6666666665,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "d2b4c43a6ef489e824bac29f1e7d45027e01d9e8",
          "message": "build(deps): Bump taiki-e/install-action from 2.90.10 to 2.90.11 (#755)\n\nBumps [taiki-e/install-action](https://github.com/taiki-e/install-action) from 2.90.10 to 2.90.11.\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/893d6ee8d714b6c7dfe2bcd94e5759e9a7958a7e...073e1fd0bc889c9aee68dbaaa927cde1b5653a83)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.11\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-07T12:29:43Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/d2b4c43a6ef489e824bac29f1e7d45027e01d9e8"
        },
        "date": 1796647234935,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6365150,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1601246050,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 481102850,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 520384150,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6252568.333333333,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 768411800,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4344015300,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3504589150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5497576.260504202,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6871369.78021978,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 24027861.875,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15600787.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1136489850,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 119732870,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 530938450,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1914327.6851851852,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2873677.777777778,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1160340850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1920554.513888889,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6165605.555555556,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2101779.545454546,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2158721.176046176,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2139000,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1912509850,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1282627050,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8405958.333333334,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 427310225,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1976379.1666666667,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2956702.9411764704,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796737127947,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5952533.333333334,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1405654900,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 325148750,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 366890725,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4594244.140625,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 570222100,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2826644050,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2938829700,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5120923.75,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6077225.111111111,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 20606345.454545453,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 13125225,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 682610000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 77474382.29166666,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 355073375,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1326750.5910165485,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2003104.1666666665,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 737775850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1323507.5187969925,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5453880,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1496594.8697916665,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1516276.0416666667,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1482015.6073446327,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1329539800,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 973158850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 7441964.955357143,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 280340625,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1383762.7591706538,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2053452.0833333335,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796829356009,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6423768.75,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1536519650,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 480203800,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 507563550,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6409316.785714285,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 787013500,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4521192500,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3582966550,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5615627.94117647,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6995559.684065934,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23547383.333333336,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15839133.333333334,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1141815000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 117830750,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 522726200,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1956230.7692307692,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2921002.9411764704,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1184845450,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1945734,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6255862.5,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2133090.610047847,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2197558.373205742,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2174691.304347826,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1968013250,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1289256000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8383452.407407408,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 432430475,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2007708.3333333335,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2990929.4117647056,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1796922866885,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6012143.75,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1967291350,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 432443375,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 459748400,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 5469482.589285715,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 688035000,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3468552300,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3622986550,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5759279.270833334,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6086564.777777778,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 24093365.476190478,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 16430450,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 932011700,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 106093315.55555555,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 423869325,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1621631.5972222222,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2505755,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 970637700,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1620586.4864864866,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5793194.444444444,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1766657.1428571427,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1815185.2272727273,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1822845.4545454546,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1869089600,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1292399000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8203330.555555556,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 366079125,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1685070.3448275863,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2594239.4736842103,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797014270243,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5797688.888888889,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1155742300,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 245345275,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 295356925,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3828269.791666667,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 466944175,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2434570300,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2675190250,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5133932.986111111,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5599419.852941176,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18051971.25,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 12207900,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 499242975,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 53450100.5952381,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 263039125,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1085828.7247636085,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1590687.8472222222,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 565101400,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1091095.6331045004,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5432660,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1187036.2556561087,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1313690.233785822,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1200583.3095238095,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1016150900,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 719541350,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6337818.75,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 209838183.3333333,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1153442.68852459,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1631394.1228070175,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797095612614,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6265075,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1439457100,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 960546100,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 941292575,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4147192.8571428573,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 539919200,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2677080350,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2826833050,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5627984.901960785,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6430620.982142857,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 17670598.214285716,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 14464587.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 494373800,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 56395472.222222224,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 278113350,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1172785.223880597,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1967838.4615384615,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 616818900,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1194597.0935960591,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5950983.333333334,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1351226.5625,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1296866.9973544974,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1346493.3631484795,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1344726200,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 899377700,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8062531.875,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 240633383.3333333,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1208372.3466981133,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1915156.9444444445,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797178987692,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6454062.5,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1732403500,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 487226975,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 509973350,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6298248.611111111,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 774879000,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 5110988850,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3687434100,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5629455,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6981022.066326531,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 24141894.444444444,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 16019650,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1143755950,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 120953664.28571428,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 567616950,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1960244,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 3034180.769230769,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1171714850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1965058,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6183044.444444444,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2156528.827751196,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2182025.4545454546,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2188597.8260869565,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1952972000,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1282985050,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8580337.17948718,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 444303525,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2041072.9166666665,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 3015167.6470588236,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797270768663,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6546268.75,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1716305000,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 490491650,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 507044400,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6243255.25,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 773319800,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3677213250,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3614676450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5621623.529411765,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6949260.992063493,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23336847.368421055,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 16103916.666666668,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1135768600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 118299207.14285713,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 515280050,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1934222,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2895088.2352941176,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1315533450,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1936970,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6152068.75,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2111276.505312869,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2154620.909090909,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2185104.5454545454,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1939039650,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1279380750,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8160928.333333334,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 430989550,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2002193.75,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2963250,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797371964758,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5495600,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1085692650,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 238696825,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 294834525,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3415595.5,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 443521275,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2489969850,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2451593000,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5042013.815789474,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5364636.111111111,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 15481258.059210528,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 10410110,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 472430675,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 49836216.66666667,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 230903416.6666667,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 973011.4548494983,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1430591.7748917749,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 473791450,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 987380.9523809524,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5181005,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1071840.2317290553,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1113994.1798941798,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1095292.9393939395,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 798325200,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 637408250,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5387158.739495799,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 184894616.6666667,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1023269.4716981133,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1482057.1428571427,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797428913798,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6493562.5,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1841537550,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 490058775,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 515805650,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6359160.333333333,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 772848500,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4175422350,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3760171450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5736739.0625,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6805817.307692308,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23642061.568627454,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 16615033.333333334,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1142065650,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 128784919.04761904,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 533371900,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1979830,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2964314.705882353,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1200509850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1959516,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6267868.75,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2126899.891774892,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2199959.393939394,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2185565.217391304,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2054166650,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1445923000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8413669.57236842,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 443730800,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2035047.9166666667,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 3016341.176470588,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797497297777,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5997056.25,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1618943800,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 411559525,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 467926850,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 5435247.05882353,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 681877550,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3343640750,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3457545850,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5870590.234375,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5987264.453125,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 22050766.666666664,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15196600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 924235600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 98102316.66666666,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 419934175,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1577153.1655225018,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2457394.736842105,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 930422850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1581471.2752525252,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5627222.222222222,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1801359.8557692308,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1836204.4871794872,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1909996,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1871641250,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1132286850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 7828564.560439561,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 353746800,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1679400.2631578948,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2561375,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "e1ce045ea54503ca8012aaecd93c508da18b7a1a",
          "message": "chore: release v1.3.2 (#764)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-08T08:19:26Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/e1ce045ea54503ca8012aaecd93c508da18b7a1a"
        },
        "date": 1797583669394,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6337937.5,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1740559200,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 484228700,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 515262400,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6229325.416666666,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 771441100,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4370092150,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3742676650,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5601346.568627451,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6948399.603174603,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23545451.515151516,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15538462.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1132810650,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 126585493.57142857,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 525604550,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1926220,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2876285.294117647,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1153279450,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1908480,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6140333.333333334,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2111180.8333333335,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2147352.380952381,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2126584.782608696,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2197113550,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1434829850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 9096429.097222222,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 435790075,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2001611.3636363638,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2963335.294117647,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "15c754955cb2091a49e252c768e808d2953deadf",
          "message": "chore: release v1.3.3 (#777)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-18T21:51:17Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/15c754955cb2091a49e252c768e808d2953deadf"
        },
        "date": 1797668119090,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5941566.666666666,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1415952350,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 327951075,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 356471700,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4579209.166666666,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 580631300,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3313018800,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3732756200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5437979.411764706,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5724495.3125,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 19638818.18181818,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 13400687.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 685397350,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 73320955,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 361418875,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1318742.8904428906,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1989043.4782608696,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 733276050,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1332819.8701298703,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5539345,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1482831.6761363638,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1508123.828125,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1487486.3636363638,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1277959600,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 925552600,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6723775.16025641,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 279668850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1382365.811965812,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2044441.6666666665,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797755663282,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5952906.25,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1686173650,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 417506200,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 465979475,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 5455882.516339869,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 687172650,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4644285850,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3481358750,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5670718.75,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5768870.46875,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23584471.794871796,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15747600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 887937650,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 94934186.1111111,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 404796675,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1567074.6598639456,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2394637.5,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 916839500,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1563190.576923077,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5908455.555555556,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1779708.2908163266,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1800605.982905983,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1755821.658986175,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1573245600,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1096778450,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8038139.285714285,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 345144650,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1650408.675213675,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2486937.5,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797844776704,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6340450,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1718551350,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 476561275,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 504945900,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6403956.428571429,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 763794200,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3587571400,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3615873450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5517830.882352941,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6882237.142857144,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23812975,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15092725,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1132432550,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 129613498.21428572,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 508567050,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1898544.4444444445,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2868332.352941177,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1146435550,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1899679.3255131966,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6070655.555555556,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2215199.263157895,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2155431.515151515,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2128104.347826087,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2159091200,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1430649400,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8148883.597883598,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 444641100,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1959046,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2941761.7647058824,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1797931199541,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6727950,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1693399650,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 486677850,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 511439100,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6286632.962962963,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 771928700,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3648357450,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3626543450,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5549881.470588235,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6939815,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23747490,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 16514483.333333334,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 1136008250,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 135201589.28571427,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 530453000,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1938774,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2906652.9411764704,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1176328250,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1926708,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6164927.777777778,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2206355.955882353,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2170755.470588235,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2138628.2608695654,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 2000451700,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1559947300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8474305.555555556,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 433242325,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2017529.1666666665,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2980579.4117647056,
            "unit": "ns"
          }
        ]
      },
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
          "id": "c641770eaa96d6f222f297c093a0bcadd37ecdd4",
          "message": "fix: clear the osv findings of Scorecard (#781)\n\nBump serde_json to 1.0.157 in the fuzz and spike lockfiles\n(RUSTSEC-2026-0649, -0650, -0659) and give osv-scanner the\nsame ignore list as cargo audit for the zvariant notices.\n\nCo-authored-by: Matthias Eggert <dem.matze@gmail.com>\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-19T16:32:00Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/c641770eaa96d6f222f297c093a0bcadd37ecdd4"
        },
        "date": 1798016771821,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5360700,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1272533350,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 263213275,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 310826050,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3591377.7173913047,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 459522850,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2604223900,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2726233600,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5397641.911764706,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5865452.864583334,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 17197865.44117647,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 10320860,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 498716600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 52321637.5,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 250462650,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1041058.3867939289,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1498862.9025923016,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 500502200,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1035997.4367977527,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5212455,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1178061.111111111,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1254224.9269005847,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1137512.540849673,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 901633150,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 713149300,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5465479.263157895,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 198201550,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1107735.8958333335,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1584149,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "github-actions[bot]",
            "username": "github-actions[bot]",
            "email": "41898282+github-actions[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5",
          "message": "chore: release v1.3.4 (#786)\n\nCo-authored-by: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-24T02:29:25Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/12dcc13e6ab4c9c7368e8a67064ae6e9e5484dc5"
        },
        "date": 1798104215974,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6077106.25,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1694668050,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 345614300,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 378143350,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4928417.857142856,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 611666850,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3176673750,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 4431854250,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5753752.156862745,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6018476.5625,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 21451704.166666664,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 14031483.333333332,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 684115000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 76762110.06944445,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 380653000,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1392864.3609550563,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2121490.476190476,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 778711850,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1387163.5714285714,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5719172.222222222,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1561752.5974025973,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1596428.5714285714,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1552895.4545454546,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1606451700,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1043397400,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8113866.666666666,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 296211175,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1513201.1904761905,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2157434.090909091,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798190510976,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5948725,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1284646950,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 329745075,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 378474900,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4614435.464285715,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 580517050,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2797174800,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3075472800,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5482829.201680672,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5693671.875,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18548525,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 12021800,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 681410450,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 72903872.5,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 350801825,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1329842.9166666665,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1991945.8333333335,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 720294050,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1326589.338235294,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5512161.111111112,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1473512.1744791665,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1530430.9895833335,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1479009.8484848484,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1261233300,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 925799450,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6373738.055555556,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 278114200,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1378234.1269841269,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2041837.5,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798275662619,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6380031.25,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1617978650,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 466559025,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 511719650,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 6292227.380952381,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 779631050,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 4101498750,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3753021200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5401105.602240896,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 6752376.020408163,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23996606.363636363,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15685275,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 864308100,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 94402116.66666666,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 534842450,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1922690,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2834902.777777778,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 1051212600,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1928328,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 6195181.25,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 2101936.875,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 2184353.0594405592,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 2137106.5217391304,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1864393300,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1223554750,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8527476.406926407,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 398939875,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 2003340,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2896400,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798362671820,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5980738.888888888,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1351528950,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 333054650,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 389856100,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4513553.75,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 560364450,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2907495800,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3012685550,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5368627.124183007,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5887466.059027778,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18368831.623931624,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 11999000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 709990200,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 71424371.66666666,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 339128650,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1305791.6666666665,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2047485.4166666665,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 731029050,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1306499.888888889,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5472966.666666667,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1463885.15625,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1513441.4930555555,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1475054.3290043292,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1288757650,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 926622400,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6617835.064935065,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 285478850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1374311.324278438,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2103320.833333333,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798452715402,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5584794.444444444,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1092496150,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 246843083.33333334,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 286259375,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3329654.4270833335,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 429986275,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2361944750,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2506406200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 4995064.118629908,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5288071.428571429,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 14239550.43859649,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 10692340,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 464759000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 50976192.41071428,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 241216075,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1020539.3225806451,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1451841.3157894737,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 495468525,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1041364.4471153846,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5194915,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1100789.1666666667,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1128583.59375,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1141764.8317267038,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 868376050,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 648739900,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 4956350.879120879,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 187796016.66666666,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1076842.5,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1515481.5555555555,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798538196035,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5946305.555555556,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1367174300,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 329201625,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 361314850,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 4656033.821428571,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 563016250,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2761000900,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2776640850,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5514612.418300654,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5834486.805555556,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 18135624.64285714,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 12635240,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 671953000,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 72325320.83333334,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 354890950,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1336170.8333333335,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2016128,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 726168550,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1330436.3451086958,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5482538.888888888,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1469741.5873015872,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1514381.9791666665,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1487445.874065555,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1275067900,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 910002050,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 6444939.583333334,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 274071625,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1387277.0379854888,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2066789.5833333333,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798623808417,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 6044712.5,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1765517050,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 393465625,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 464781775,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 5458220.588235294,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 679362700,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3296585350,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3359441650,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5808062.428571429,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5819499.330357143,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 21558699.34640523,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15076625,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 830677550,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 95146657.14285713,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 413860925,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1555484.6153846155,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2407162.5,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 906869400,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1611370.4545454546,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5935166.666666666,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1750518.492063492,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1779876.4285714286,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1916449.4444444445,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1570970400,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1141528000,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 7665286.805555556,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 336063850,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1640854.612244898,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2494072.5,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798710313014,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5489072.222222222,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1274772850,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 257165200,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 320221650,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3609496.0144927534,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 446805725,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2548643900,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2616899200,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 4888771.052631579,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5503583.823529412,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 17273175,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 11963770,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 497544150,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 54647953.125,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 251472625,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1071938.431372549,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1565065.5330634278,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 516099200,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1070864.4444444445,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5331950,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1189690.5555555555,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1226933.3333333333,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1127390.6565656564,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1069907050,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 698632600,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5764410.111111111,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 191698050,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1080729.2307692308,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1563151.8867924528,
            "unit": "ns"
          }
        ]
      },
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
          "id": "440ecbf3a2c7f5750cbd5f0f9a9420215a94e754",
          "message": "ci(nightly): only warn about lints new in beta (#791)\n\nA lint that a Rust beta adds failed the night before anyone could act on\nit. It is an annotation now. Errors, lints the workspace denies and\nfailing tests still fail the job.\n\n\nClaude-Session: https://claude.ai/code/session_01UrEomNUaEtME22yUz7ftck\n\nCo-authored-by: Claude <noreply@anthropic.com>",
          "timestamp": "2026-12-24T09:35:04Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/440ecbf3a2c7f5750cbd5f0f9a9420215a94e754"
        },
        "date": 1798797962660,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5858627.777777778,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1213234700,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 257456675,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 298755100,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 3580543.5267857146,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 454416475,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 2588922800,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 2500604150,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 4881182.777777778,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5395248.529411765,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 15482256.944444444,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 11907750,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 503583800,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 53657755.83333333,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 261831825,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1081440.7947686117,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 1613368.3068633012,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 525132650,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1052588.7719298245,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5282811.111111111,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1160461.5909090908,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1195504.2397660818,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1180946.3203463203,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1006978850,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 715320250,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 5087660.263157895,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 216019483.3333333,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1147853.3012820513,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 1730234.5982142857,
            "unit": "ns"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "name": "dependabot[bot]",
            "username": "dependabot[bot]",
            "email": "49699333+dependabot[bot]@users.noreply.github.com"
          },
          "committer": {
            "name": "GitHub",
            "username": "web-flow",
            "email": "noreply@github.com"
          },
          "id": "605bc90bc2859b7e3d91edb063e5776536cc4a6b",
          "message": "build(deps): Bump the codeql-action group with 3 updates (#798)\n\nBumps the codeql-action group with 3 updates: [github/codeql-action/init](https://github.com/github/codeql-action), [github/codeql-action/analyze](https://github.com/github/codeql-action) and [github/codeql-action/upload-sarif](https://github.com/github/codeql-action).\n\n\nUpdates `github/codeql-action/init` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/analyze` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\nUpdates `github/codeql-action/upload-sarif` from 4.39.5 to 4.39.7\n- [Release notes](https://github.com/github/codeql-action/releases)\n- [Changelog](https://github.com/github/codeql-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/github/codeql-action/compare/915412ff23e8b7659517e607487dbeae018f2934...536ab0cf61cdc964bbc218ac93b5274e7c297b2c)\n\n---\nupdated-dependencies:\n- dependency-name: github/codeql-action/init\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/analyze\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n- dependency-name: github/codeql-action/upload-sarif\n  dependency-version: 4.39.7\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: codeql-action\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2027-01-01T18:25:02Z",
          "url": "https://github.com/nobuddyorg/PeekBuddy/commit/605bc90bc2859b7e3d91edb063e5776536cc4a6b"
        },
        "date": 1798882336583,
        "tool": "customSmallerIsBetter",
        "benches": [
          {
            "name": "query.broad_name_rare_kind_1m",
            "value": 5884075,
            "unit": "ns"
          },
          {
            "name": "query.changes_since_1m",
            "value": 1672582050,
            "unit": "ns"
          },
          {
            "name": "query.days336_hidden_count",
            "value": 420713100,
            "unit": "ns"
          },
          {
            "name": "query.days336_name_nowhere",
            "value": 479579350,
            "unit": "ns"
          },
          {
            "name": "query.days336_open",
            "value": 5726893.604108309,
            "unit": "ns"
          },
          {
            "name": "query.days336_scroll_200_pages",
            "value": 686905900,
            "unit": "ns"
          },
          {
            "name": "query.export_1m_rows",
            "value": 3372352700,
            "unit": "ns"
          },
          {
            "name": "query.export_name_1m_rows",
            "value": 3587818750,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_1m",
            "value": 5824662.152777778,
            "unit": "ns"
          },
          {
            "name": "query.filtered_first_default_1m",
            "value": 5947296.875,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_10m",
            "value": 23112064.583333336,
            "unit": "ns"
          },
          {
            "name": "query.fts_lookup_root_1m",
            "value": 15042712.5,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_10m",
            "value": 838670600,
            "unit": "ns"
          },
          {
            "name": "query.hidden_count_1m",
            "value": 89484458.33333333,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_first_1m",
            "value": 465041600,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_poll_1m",
            "value": 1598455.2941176472,
            "unit": "ns"
          },
          {
            "name": "query.name_dat_scroll_1m",
            "value": 2496663.157894737,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_first_1m",
            "value": 926461700,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_poll_1m",
            "value": 1606387.037037037,
            "unit": "ns"
          },
          {
            "name": "query.name_e1_scroll_1m",
            "value": 5875622.222222222,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_10m",
            "value": 1811274.5192307692,
            "unit": "ns"
          },
          {
            "name": "query.page_keyset_default_10m",
            "value": 1841288.3771929825,
            "unit": "ns"
          },
          {
            "name": "query.page_newest_default_1m",
            "value": 1788798.8801054019,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m",
            "value": 1647008750,
            "unit": "ns"
          },
          {
            "name": "query.regex_post_filter_1m_pages",
            "value": 1129016750,
            "unit": "ns"
          },
          {
            "name": "query.subtree_resolve_10m",
            "value": 8036203.529411765,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_first_1m",
            "value": 371144775,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_poll_1m",
            "value": 1880519.7647058824,
            "unit": "ns"
          },
          {
            "name": "query.subtree_root_scroll_1m",
            "value": 2913226.470588235,
            "unit": "ns"
          }
        ]
      }
    ]
  }
}