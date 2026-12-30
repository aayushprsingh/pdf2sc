// The limits of the receiving side, all in one place (docs/send.md, docs/send-deploy.md). Original code.

export const DAY_MS = 24 * 3600 * 1000;

export const MAX_FILE = 25 * 1024 * 1024; // each file
export const MAX_REFUSED = 2 * MAX_FILE; // read and thrown away of a file that is refused, so that its sender gets the answer
export const REFUSED_MS = 60_000; // and no longer than this: 25 MB come in it at 3.5 Mbit/s
export const MAX_FORM = 16 * 1024; // the form without the files, in bytes
export const MAX_NOTE = 2000; // characters
export const MAX_CONTACT = 200;

export const SENDER_PER_DAY = 5; // sendings of one sender
export const SENDER_MISSES = 20; // wrong codes of one sender; a right one is always accepted
export const ALL_PER_DAY = 40; // sendings of everybody together
export const BUCKET = 5 * 1000 ** 3; // half of what R2 gives free each month

// How much may come in a day, from one sender and from everybody (docs/decisions/132-room-for-weeks.md). The last part of
// the bucket is a reserve, in which both are half as much. One file of the full size fits in each of these numbers.
export const RESERVE = BUCKET / 2;
export const BYTES = { sender: 2 * MAX_FILE, all: 8 * MAX_FILE };
export const BYTES_IN_RESERVE = { sender: MAX_FILE, all: 4 * MAX_FILE };

export const KEEP_DAYS = 350; // so that all is gone before 12 months, also when the fetching comes a week later
export const UNFINISHED_MS = DAY_MS / 24; // never confirmed: it goes in the next night, but not while it still comes in
