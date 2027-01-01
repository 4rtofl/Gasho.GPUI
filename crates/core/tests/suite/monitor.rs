// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The hardware monitor's messages and what the screen makes of them (4rtofl/Gasho.GPUI#1259), in the order of what it
//! asks: a test named `cN_…` is of its condition N.

#![cfg(feature = "canary")]

use gasho_gpui_core::state::{ClientToHub, HubToClient, MachineInfo};
use gasho_gpui_core::trial::monitor::{
    GpuUnreadable, GpuVendor, History, MOST, MonitorDisk, MonitorGpu, MonitorSample, Series, Watch, amount,
    disk_amount, ends, gpu_name,
};
use serde_json::{Value, json};

fn sample(json: Value) -> MonitorSample {
    serde_json::from_value(json).unwrap()
}

/// The CPU `usage` in use, read `seconds` after the first.
fn cpu(seconds: f64, usage: f64) -> MonitorSample {
    sample(json!({"at": 1_700_000_000_000f64 + seconds * 1000., "cpu": {"usage": usage}}))
}

/// What of the CPU's line each of its pieces holds, without where its points are.
fn values(history: &History, series: Series) -> Vec<Vec<f64>> {
    (history.line(series).into_iter())
        .map(|piece| piece.into_iter().map(|(_, value)| value).collect())
        .collect()
}

#[test]
fn c1_a_value_is_read_with_all_gasho_daemon_tells() {
    let message: HubToClient = serde_json::from_value(json!({
        "type": "machine.monitor", "machine": "m1", "sample": {
            "at": 1000, "cpu": {"usage": 12.5, "cores": [10, 15], "load1": 2.31},
            "memory": {"total": 32, "used": 17, "swapTotal": 2, "swapUsed": 1},
            "gpus": [{"id": "0000:01:00.0", "name": "RTX", "vendor": "nvidia", "usage": 40, "memoryUsed": 3,
                "memoryTotal": 12, "clockMhz": 1200, "clockMaxMhz": 2100}],
            "disks": [{"mount": "/", "fs": "ext4", "total": 512, "used": 412}],
            "diskIo": {"readBytesPerSec": 5, "writeBytesPerSec": 6},
            "net": {"rxBytesPerSec": 7, "txBytesPerSec": 8, "interfaces": []}, "later": 1
        }
    }))
    .unwrap();
    let HubToClient::MachineMonitor { machine, sample } = message else {
        panic!("another message: {message:?}");
    };
    let sample = sample.expect("a value");
    assert_eq!((machine.as_str(), sample.at), ("m1", 1000.));
    let cpu = sample.cpu.expect("the CPU");
    assert_eq!(
        (cpu.usage, cpu.cores.map(|cores| cores.len()), cpu.load1),
        (12.5, Some(2), Some(2.31))
    );
    let memory = sample.memory.expect("the memory");
    assert_eq!((memory.total, memory.used), (32., 17.));
    let gpus = sample.gpus.expect("the GPUs");
    assert_eq!(gpus[0].vendor, Some(GpuVendor::Nvidia));
    assert_eq!((gpus[0].usage, gpus[0].clock_mhz), (Some(40.), Some(1200.)));
    assert_eq!(sample.disks.expect("the disks")[0].mount, "/");
    let io = sample.disk_io.expect("their speeds");
    assert_eq!((io.read_bytes_per_sec, io.write_bytes_per_sec), (5., 6.));
    let net = sample.net.expect("the network");
    assert_eq!((net.rx_bytes_per_sec, net.tx_bytes_per_sec), (7., 8.));
}

#[test]
fn c1_the_latest_value_is_the_one_shown() {
    let mut history = History::default();
    assert!(history.latest().is_none());
    history.push(cpu(0., 10.));
    history.push(cpu(2., 20.));
    assert_eq!(history.latest(), Some(&cpu(2., 20.)));
}

#[test]
fn c2_a_line_is_five_minutes_wide_and_ends_at_its_right() {
    let mut history = History::default();
    history.push(cpu(0., 10.));
    history.push(cpu(3., 20.));
    assert_eq!(history.line(Series::Cpu), [vec![(0.99, 10.), (1., 20.)]]);

    // What is older than five minutes goes, and there are no more points than the line has room for.
    for i in 2..400 {
        history.push(cpu(f64::from(i) * 2., f64::from(i)));
    }
    let line = history.line(Series::Cpu);
    assert_eq!(line.len(), 1);
    assert_eq!(line[0].len(), MOST);
    assert!(line[0].iter().all(|(x, _)| (0. ..=1.).contains(x)));
    assert_eq!(line[0].last(), Some(&(1., 399.)));
}

#[test]
fn c2_a_line_breaks_where_nothing_came_for_more_than_five_seconds() {
    let mut history = History::default();
    for (at, usage) in [(0., 1.), (2., 2.), (7., 3.), (12.5, 4.), (14., 5.)] {
        history.push(cpu(at, usage));
    }
    assert_eq!(values(&history, Series::Cpu), [vec![1., 2., 3.], vec![4., 5.]]);

    // The same where a value came without what the line is of: one left out does not break it, and more do.
    let mut history = History::default();
    let read = |at: f64, read: bool| {
        let gpus = json!([{"id": "a", "usage": 50}]);
        let mut value = json!({"at": at * 1000.});
        if read {
            value["gpus"] = gpus;
        }
        sample(value)
    };
    for (at, there) in [
        (0., true),
        (2., false),
        (4., true),
        (6., false),
        (8., false),
        (10., true),
    ] {
        history.push(read(at, there));
    }
    assert_eq!(values(&history, Series::Gpu("a")), [vec![50., 50.], vec![50.]]);
    assert!(values(&history, Series::Gpu("b")).is_empty());
    assert!(values(&history, Series::Memory).is_empty());
}

#[test]
fn c2_a_clock_set_back_starts_the_line_anew_and_a_value_told_again_is_one_point() {
    let mut history = History::default();
    history.push(cpu(100., 1.));
    history.push(cpu(102., 2.));
    history.push(cpu(102., 3.));
    assert_eq!(values(&history, Series::Cpu), [vec![1., 3.]]);
    history.push(cpu(0., 4.));
    assert_eq!(history.line(Series::Cpu), [vec![(1., 4.)]]);
}

#[test]
fn c2_each_line_has_its_own_values() {
    let mut history = History::default();
    history.push(sample(json!({
        "at": 0, "cpu": {"usage": 10}, "memory": {"total": 200, "used": 50},
        "gpus": [{"id": "a", "usage": 30}, {"id": "b", "usage": 40}, {"id": "c"}],
        "diskIo": {"readBytesPerSec": 5, "writeBytesPerSec": 6},
        "net": {"rxBytesPerSec": 7, "txBytesPerSec": 8}
    })));
    for (series, value) in [
        (Series::Cpu, 10.),
        (Series::Memory, 25.),
        (Series::Gpu("a"), 30.),
        (Series::Gpu("b"), 40.),
        (Series::Read, 5.),
        (Series::Written, 6.),
        (Series::Received, 7.),
        (Series::Sent, 8.),
    ] {
        assert_eq!(values(&history, series), [vec![value]], "{series:?}");
    }
    assert!(values(&history, Series::Gpu("c")).is_empty());
}

#[test]
fn c2_a_line_says_from_what_to_what_it_goes() {
    let mut history = History::default();
    assert_eq!(ends(&history.line(Series::Cpu)), None);
    for (at, usage) in [(0., 20.), (2., 5.), (20., 40.), (22., 30.)] {
        history.push(cpu(at, usage));
    }
    assert_eq!(ends(&history.line(Series::Cpu)), Some((5., 40.)), "over its pieces");
}

fn watched(machine: Option<&str>) -> Value {
    serde_json::to_value(ClientToHub::MonitorWatch {
        machine: machine.map(str::to_owned),
    })
    .unwrap()
}

#[test]
fn c3_what_is_watched_is_told_once_and_that_nothing_is() {
    assert_eq!(watched(Some("m1")), json!({"type": "monitor.watch", "machine": "m1"}));
    assert_eq!(watched(None), json!({"type": "monitor.watch"}));

    let mut watch = Watch::default();
    let mut told = Vec::new();
    for machine in [None, Some("m1"), Some("m1"), Some("m2"), None, None, Some("m2")] {
        watch.tell(machine, |message| {
            told.push(serde_json::to_value(message).unwrap());
            true
        });
    }
    // Nothing is watched until it is told otherwise.
    assert_eq!(
        told,
        [
            watched(Some("m1")),
            watched(Some("m2")),
            watched(None),
            watched(Some("m2"))
        ]
    );
    assert!(watch.watches("m2") && !watch.watches("m1"));
}

#[test]
fn c4_what_could_not_be_told_and_what_was_told_on_another_connection_are_told_again() {
    let mut watch = Watch::default();
    assert!(watch.knows(None), "of a new connection");
    assert!(!watch.tell(Some("m1"), |_| false));
    assert!(!watch.watches("m1"), "not told, it is not watched");
    assert!(!watch.knows(Some("m1")), "it is to be told again");
    assert!(watch.tell(Some("m1"), |_| true));
    assert!(watch.knows(Some("m1")) && !watch.knows(Some("m2")) && !watch.knows(None));
    assert!(!watch.tell(Some("m1"), |_| true), "told already");

    watch.forget();
    assert!(!watch.watches("m1"));
    assert!(watch.tell(Some("m1"), |_| true), "on the new connection");
    assert!(!watch.tell(None, |_| false));
    assert!(watch.watches("m1"), "it was not told that nothing is watched");
    assert!(watch.tell(None, |_| true));
}

#[test]
fn c5_gpus_that_cannot_be_read_are_told_from_none_and_leave_the_rest() {
    let of = |gpus: Value| {
        let sample = sample(json!({"at": 0, "cpu": {"usage": 1}, "gpus": gpus}));
        assert!(sample.cpu.is_some(), "the rest is read");
        sample.gpus
    };
    assert_eq!(sample(json!({"at": 0})).gpus, None);
    assert_eq!(of(Value::Null), None);
    assert_eq!(of(json!("later")), None, "of another shape");
    assert_eq!(of(json!([{"name": "no id"}])), None, "none this app can read");
    assert_eq!(of(json!([])), Some(Vec::new()));

    let gpus = of(json!([
        {"id": "a", "vendor": "intel", "clockMhz": 300, "unreadable": "permission"},
        {"id": "b", "vendor": "later", "unreadable": "later"},
        {"id": "c", "unreadable": "driver"}
    ]))
    .unwrap();
    let why: Vec<_> = gpus.iter().map(|gpu| gpu.unreadable).collect();
    assert_eq!(
        why,
        [
            Some(GpuUnreadable::Permission),
            Some(GpuUnreadable::Unsupported),
            Some(GpuUnreadable::Driver)
        ]
    );
    assert_eq!(gpus[0].clock_mhz, Some(300.));
}

#[test]
fn c6_a_gpu_is_named_by_itself_or_by_who_made_it() {
    let gpu = |json: Value| -> MonitorGpu { serde_json::from_value(json).unwrap() };
    for (json, name) in [
        (
            json!({"id": "a", "name": "GeForce RTX 4090", "vendor": "nvidia"}),
            "GeForce RTX 4090",
        ),
        (json!({"id": "a", "name": " ", "vendor": "amd"}), "AMD GPU"),
        (json!({"id": "a", "vendor": "intel"}), "Intel GPU"),
        (json!({"id": "apple", "vendor": "apple"}), "Apple GPU"),
        (json!({"id": "a", "vendor": "other"}), "GPU"),
        (json!({"id": "a"}), "GPU"),
    ] {
        assert_eq!(gpu_name(&gpu(json)), name);
    }
}

#[test]
fn c7_a_gasho_daemon_says_whether_it_can_be_watched() {
    let machine = |more: Value| -> MachineInfo {
        let mut json = json!({"id": "m1", "name": "box", "connected": true});
        json.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        serde_json::from_value(json).unwrap()
    };
    assert!(machine(json!({"canMonitor": true})).can_monitor);
    assert!(!machine(json!({})).can_monitor);
    assert!(!machine(json!({"canMonitor": null})).can_monitor);
}

#[test]
fn a_message_without_a_value_says_that_none_comes() {
    for json in [
        json!({"type": "machine.monitor", "machine": "m1"}),
        json!({"type": "machine.monitor", "machine": "m1", "sample": null}),
    ] {
        let read: HubToClient = serde_json::from_value(json).unwrap();
        assert!(
            matches!(read, HubToClient::MachineMonitor { sample: None, .. }),
            "{read:?}"
        );
    }
}

#[test]
fn amounts_are_in_the_unit_that_keeps_them_short() {
    const MB: f64 = 1024. * 1024.;
    for (bytes, written) in [
        (0., "0 B"),
        (820., "820 B"),
        (1536., "1.5 KB"),
        (300. * 1024., "300 KB"),
        (1.25 * MB, "1.2 MB"),
        (118. * MB, "118 MB"),
        (1.5 * 1024. * MB, "1.5 GB"),
        // Rounded to the next unit, it is written in that.
        (1023.9 * 1024., "1.0 MB"),
    ] {
        assert_eq!(amount(bytes), written);
    }
    let disk = |used: f64, total: f64| {
        disk_amount(&MonitorDisk {
            mount: "/".into(),
            total: total * 1024. * MB,
            used: used * 1024. * MB,
        })
    };
    assert_eq!(disk(412.3, 512.), "412 / 512 GB");
    assert_eq!(disk(0.04, 0.5), "0.0 / 0.5 GB");
}
