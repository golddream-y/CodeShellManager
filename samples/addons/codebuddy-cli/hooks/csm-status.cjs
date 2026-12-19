#!/usr/bin/env node
// A CodeBuddy Code hook (samples/addons/codebuddy-cli): report the end of a turn, and permission
// prompts, to CodeShellManager as an OSC 7501 Program Status report written to the session's
// terminal.
//
// CodeBuddy gives a hook its JSON on stdin and captures the hook's stdout, so stdout does not
// reach the terminal CodeShellManager reads. The report therefore goes straight to the terminal
// device (CONOUT$ on Windows, /dev/tty elsewhere), which is the pseudo terminal the app hosts.
//
// The fields are documented in CodeBuddy's own hooks reference (2.191.3, `docs/en/cli/hooks.md`
// in the package): Stop carries session_id, transcript_path, stop_hook_active; Notification
// carries notification_type and message. There is no "last reply" field, so the reply text is
// read from the transcript JSONL's last assistant entry (the same line shape CodeBuddy writes:
// {type: "assistant", message: {content: [...]}}).
//
// Limits (docs/addons.md, "CodeBuddy completion signal"): the report carries no id, so it lands on
// the session's root record; the message is clipped to the protocol's 2048 bytes; a hook that
// cannot open the terminal exits 0 and reports nothing (the add-on's screen rules still apply).
'use strict';

const fs = require('node:fs');

function readStdin() {
  try {
    return fs.readFileSync(0, 'utf8');
  } catch {
    return '';
  }
}

// The last assistant text in the conversation JSONL, or '' when there is none. Lines that do not
// parse are skipped: a transcript being appended to may end mid-line.
function lastAssistantText(path) {
  if (!path) return '';
  let text = '';
  let lines;
  try {
    lines = fs.readFileSync(path, 'utf8').split('\n');
  } catch {
    return '';
  }
  for (const line of lines) {
    if (!line.trim()) continue;
    let entry;
    try {
      entry = JSON.parse(line);
    } catch {
      continue;
    }
    if (!entry || entry.type !== 'assistant' || !entry.message) continue;
    const content = entry.message.content;
    const parts = [];
    if (typeof content === 'string') {
      parts.push(content);
    } else if (Array.isArray(content)) {
      for (const block of content) {
        if (block && block.type === 'text' && typeof block.text === 'string') parts.push(block.text);
      }
    }
    const joined = parts.join('\n').trim();
    if (joined) text = joined;
  }
  return text;
}

function clip(text, maxBytes) {
  const bytes = Buffer.from(text, 'utf8');
  if (bytes.length <= maxBytes) return text;
  let end = maxBytes;
  while (end > 0 && (bytes[end] & 0xc0) === 0x80) end -= 1;
  return bytes.subarray(0, end).toString('utf8');
}

function base64(text) {
  return Buffer.from(text, 'utf8').toString('base64');
}

function writeToTerminal(sequence) {
  const devices = process.platform === 'win32' ? ['CONOUT$'] : ['/dev/tty'];
  for (const device of devices) {
    try {
      const fd = fs.openSync(device, 'w');
      fs.writeSync(fd, sequence);
      fs.closeSync(fd);
      return true;
    } catch {
      // Try the next device; with none, the hook stays silent.
    }
  }
  return false;
}

function report(input) {
  const fields = [];
  if (input.hook_event_name === 'Stop') {
    fields.push('state=done', 'app=codebuddy');
    const reply = clip(lastAssistantText(input.transcript_path), 2048);
    if (reply) fields.push('msg=' + base64(reply));
  } else if (input.hook_event_name === 'Notification' && input.notification_type === 'permission_prompt') {
    fields.push('state=blocked', 'kind=permission', 'app=codebuddy');
    const message = clip(String(input.message || ''), 2048);
    if (message) fields.push('msg=' + base64(message));
  }
  return fields;
}

let input = null;
try {
  input = JSON.parse(readStdin());
} catch {
  input = null;
}
if (input && typeof input === 'object') {
  const fields = report(input);
  if (fields.length) {
    const sequence = '\u001b]7501;' + fields.join(':') + '\u001b\\';
    writeToTerminal(sequence);
    // For tests and for people checking the hook by hand: the same bytes on stdout.
    if (process.env.CSM_HOOK_ECHO === '1') process.stdout.write(sequence);
  }
}
process.exit(0);
