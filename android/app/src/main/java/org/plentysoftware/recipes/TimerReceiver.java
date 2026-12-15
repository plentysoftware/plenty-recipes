package org.plentysoftware.recipes;

/** Cooking timers' alarms: 0.20.4's receiver name (alarms it set still point at it), plenty-shell's PlentyAlarm inside:
 *  it rings them and sets them again after a restart, a time change or the update itself. */
public class TimerReceiver extends org.plentysoftware.shell.PlentyAlarm {}
