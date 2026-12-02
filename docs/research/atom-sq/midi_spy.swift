// Copyright (C) 2026 The Suhina contributors
// SPDX-License-Identifier: GPL-3.0-or-later
//
// A CoreMIDI proxy for capturing a controller's wire traffic with a DAW (macOS only):
//
//     swift docs/research/atom-sq/midi_spy.swift "ATM SQ" capture.log
//
// It connects to every MIDI source and destination whose name contains the filter, and makes
// one virtual source and one virtual destination per matched port, named "<port> (spy)". In the
// DAW, turn the real ports off and choose the spy ports instead: everything the controller sends
// is logged as "in" and passed on to the DAW, everything the DAW sends is logged as "out" and
// passed on to the controller. Each line: seconds since start, direction, port, bytes in hex.
// Ctrl+C ends it. Observation of wire traffic only.

import CoreMIDI
import Foundation

setvbuf(stdout, nil, _IOLBF, 0)
let args = CommandLine.arguments
guard args.count >= 3 else {
    print("usage: swift midi_spy.swift <port name filter> <log file>")
    exit(2)
}
let filter = args[1].lowercased()
FileManager.default.createFile(atPath: args[2], contents: nil)
guard let log = FileHandle(forWritingAtPath: args[2]) else { exit(1) }
let start = Date()

func name(_ object: MIDIObjectRef) -> String {
    var value: Unmanaged<CFString>?
    MIDIObjectGetStringProperty(object, kMIDIPropertyDisplayName, &value)
    return (value?.takeRetainedValue() as String?) ?? "?"
}

func write(_ direction: String, _ port: String, _ bytes: [UInt8]) {
    let hex = bytes.map { String(format: "%02X", $0) }.joined(separator: " ")
    let line = String(format: "%10.4f", Date().timeIntervalSince(start)) + " \(direction) [\(port)] \(hex)\n"
    log.write(line.data(using: .utf8)!)
    print(line, terminator: "")
}

func bytes(of list: UnsafePointer<MIDIPacketList>) -> [[UInt8]] {
    var out: [[UInt8]] = []
    var packet = list.pointee.packet
    for _ in 0..<list.pointee.numPackets {
        let data = withUnsafeBytes(of: packet.data) { Array($0.prefix(Int(packet.length))) }
        out.append(data)
        packet = MIDIPacketNext(&packet).pointee
    }
    return out
}

var client = MIDIClientRef()
MIDIClientCreateWithBlock("suhina midi spy" as CFString, &client, nil)
var input = MIDIPortRef()
var output = MIDIPortRef()
MIDIOutputPortCreate(client, "spy out" as CFString, &output)

// Controller to DAW: each matched source feeds a virtual source.
var spySources: [String: MIDIEndpointRef] = [:]
MIDIInputPortCreateWithBlock(client, "spy in" as CFString, &input) { list, context in
    let port = context.map { Unmanaged<NSString>.fromOpaque($0).takeUnretainedValue() as String } ?? "?"
    for message in bytes(of: list) {
        write("in ", port, message)
    }
    if let virtual = spySources[port] {
        MIDIReceived(virtual, list)
    }
}
for index in 0..<MIDIGetNumberOfSources() {
    let source = MIDIGetSource(index)
    let port = name(source)
    guard port.lowercased().contains(filter), !port.contains("(spy)") else { continue }
    var virtual = MIDIEndpointRef()
    MIDISourceCreate(client, "\(port) (spy)" as CFString, &virtual)
    spySources[port] = virtual
    MIDIPortConnectSource(input, source, Unmanaged.passRetained(port as NSString).toOpaque())
    print("listening to \(port)")
}

// DAW to controller: each matched destination gets a virtual destination that forwards to it.
for index in 0..<MIDIGetNumberOfDestinations() {
    let destination = MIDIGetDestination(index)
    let port = name(destination)
    guard port.lowercased().contains(filter), !port.contains("(spy)") else { continue }
    var virtual = MIDIEndpointRef()
    MIDIDestinationCreateWithBlock(client, "\(port) (spy)" as CFString, &virtual) { list, _ in
        for message in bytes(of: list) {
            write("out", port, message)
        }
        MIDISend(output, destination, list)
    }
    print("forwarding to \(port)")
}

if spySources.isEmpty {
    print("no port matches \"\(args[1])\"; is the controller connected?")
}
RunLoop.main.run()
