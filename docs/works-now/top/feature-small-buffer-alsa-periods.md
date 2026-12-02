- Buffer sizes down to 32 frames (0.7 ms at 48 kHz) in Settings › Audio and `audio.setOutput`,
  where the device allows them; on Linux `CPAL_ALSA_PERIODS` (2 to 8) sets the ALSA periods per
  buffer and `SUHINA_RING_BLOCKS` (1 to 4) how many blocks the engine renders ahead of the
  device, for systems with a real-time audio thread.
