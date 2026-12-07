# Time-stretch bench — generated measurements

- source: `/home/cbenz/Music/Transcription/Erroll Garner - Like It Is.m4a`
- excerpt length: 8.00 s, start positions: 12.00 s, 45.00 s, 100.00 s
- sample rate: 44100 Hz, 2 channel(s)
- factors: 0.1x, 0.25x, 0.5x, 1x
- duration_ratio is `output_duration × speed / input_duration`; 1.0 means the engine produced exactly the requested duration.
- onset_peak_delta_per_s is the output onset rate minus the input rate scaled by speed; the three transient ratios are Roberts & Paliwal's, computed after peak normalisation.
- No score is computed and nothing is ranked: the vector is the result.

## Engines compiled into this binary

| engine | crate | licence |
|---|---|---|
| Signalsmith | signalsmith-stretch 0.1.3 | MIT |
| Rubber Band R3 | rubberband 0.1.5 | GPL-2.0-or-later |
| SoundTouch | soundtouch 0.5.4 | LGPL-2.1 |
| timestretch | timestretch 0.16.0 | MIT |

## Excerpt at 12.00 s (8.00 s long, RMS -17.8 dBFS, spectral centroid 389 Hz)

### Measurements at 0.100x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.100 | 36.509 | 2.191 | 80.000 | 1.000 | -4.382 | 660.000 | 12.319 | 11.009 | 9.130 | 6.616 | 14.408 | 12.387 | 0.537 | 11.850 | 1.000 | 0.359 | -1.754 | 1.063 | 3.115 | 81.270 |
| Rubber Band R3 | 0.100 | 12.512 | 6.394 | 80.000 | 1.000 | -0.334 | 510.839 | 8.418 | 9.707 | 12.802 | 11.432 | 10.200 | 1.212 | 0.537 | 0.675 | 0.744 | -3.510 | -3.777 | 0.815 | 2.643 | -220.590 |
| SoundTouch | 0.100 | 1701.101 | 0.047 | 80.000 | 1.000 | -0.092 | NaN | 8.988 | 9.359 | 8.971 | 8.864 | 15.303 | 10.912 | 0.537 | 10.375 | 1.000 | -0.126 | -0.496 | 1.090 | 4.094 | -441.179 |
| timestretch | 0.100 | 33.470 | 2.390 | 80.000 | 1.000 | -0.809 | NaN | 8.380 | 9.666 | 9.901 | 8.674 | 8.951 | 0.275 | 0.537 | -0.262 | 0.698 | -0.317 | -2.591 | 0.913 | 1.427 | 232.200 |

### Measurements at 0.250x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.250 | 37.332 | 0.857 | 32.000 | 1.000 | -1.757 | 300.000 | 6.722 | 6.132 | 5.584 | 5.539 | 10.031 | 11.969 | 1.344 | 10.625 | 1.000 | -0.400 | -2.195 | 0.908 | 1.930 | 719.819 |
| Rubber Band R3 | 0.250 | 12.824 | 2.495 | 32.000 | 1.000 | -0.271 | 232.200 | 5.783 | 5.905 | 6.002 | 6.883 | 7.859 | 2.000 | 1.344 | 0.656 | 0.953 | -3.037 | -2.863 | 0.988 | 4.903 | -104.490 |
| SoundTouch | 0.250 | 982.524 | 0.033 | 32.000 | 1.000 | -0.106 | NaN | 5.211 | 5.675 | 5.522 | 5.418 | 14.732 | 10.781 | 1.344 | 9.438 | 1.000 | -0.179 | -0.498 | 1.090 | 4.218 | -127.710 |
| timestretch | 0.250 | 20.388 | 1.570 | 32.000 | 1.000 | -0.636 | NaN | 6.102 | 6.373 | 6.271 | 6.117 | 9.907 | 0.656 | 1.344 | -0.688 | 0.930 | 0.338 | -1.685 | 1.056 | 0.116 | 174.150 |

### Measurements at 0.500x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.500 | 37.275 | 0.429 | 16.000 | 1.000 | -0.692 | 180.000 | 3.627 | 3.527 | 3.385 | 3.890 | 7.095 | 12.312 | 2.688 | 9.625 | 1.000 | -0.045 | -1.347 | 0.955 | -0.135 | 92.880 |
| Rubber Band R3 | 0.500 | 8.035 | 1.991 | 16.000 | 1.000 | -0.236 | 139.320 | 2.886 | 2.816 | 1.516 | 3.678 | 4.140 | 1.375 | 2.688 | -1.312 | 0.953 | -2.256 | -1.659 | 1.020 | 3.808 | -69.660 |
| SoundTouch | 0.500 | 1007.501 | 0.016 | 16.000 | 1.000 | -0.078 | NaN | 2.622 | 2.655 | 2.442 | 2.595 | 12.462 | 9.375 | 2.688 | 6.688 | 1.000 | -0.148 | -0.463 | 0.810 | 3.233 | 824.308 |
| timestretch | 0.500 | 32.445 | 0.493 | 16.000 | 1.000 | -0.230 | NaN | 3.452 | 3.275 | 3.317 | 3.534 | 8.894 | 3.062 | 2.688 | 0.375 | 0.977 | -0.275 | -1.160 | 0.947 | 0.173 | 905.578 |

### Measurements at 1.000x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 1.000 | 43.055 | 0.186 | 8.000 | 1.000 | -0.002 | 120.000 | 0.001 | 0.002 | 0.001 | 0.001 | 7.051 | 5.375 | 5.375 | 0.000 | 1.000 | -0.000 | 0.000 | 1.000 | 0.000 | 0.000 |
| Rubber Band R3 | 1.000 | 7.043 | 1.136 | 8.000 | 1.000 | 0.007 | 92.880 | 0.072 | 0.011 | 0.070 | 0.036 | 7.000 | 5.375 | 5.375 | 0.000 | 1.000 | -0.814 | 0.066 | 0.660 | 5.303 | -46.440 |
| SoundTouch | 1.000 | 638.292 | 0.013 | 8.000 | 1.000 | -0.002 | NaN | -0.000 | 0.000 | 0.000 | 0.000 | 7.049 | 5.375 | 5.375 | 0.000 | 1.000 | 0.001 | 0.000 | 1.000 | -0.000 | 0.000 |
| timestretch | 1.000 | 17.144 | 0.467 | 8.000 | 1.000 | -0.000 | NaN | 0.000 | 0.000 | -0.000 | 0.000 | 7.049 | 5.375 | 5.375 | 0.000 | 1.000 | -0.000 | -0.000 | 1.000 | 0.000 | 0.000 |

## Excerpt at 45.00 s (8.00 s long, RMS -16.7 dBFS, spectral centroid 381 Hz)

### Measurements at 0.100x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.100 | 36.460 | 2.194 | 80.000 | 1.000 | -4.349 | 660.000 | 14.956 | 10.366 | 8.968 | 6.338 | 13.736 | 12.100 | 0.613 | 11.487 | 1.000 | -0.791 | -2.690 | 1.256 | 2.158 | 69.660 |
| Rubber Band R3 | 0.100 | 13.064 | 6.124 | 80.000 | 1.000 | -0.349 | 510.839 | 8.300 | 10.421 | 10.852 | 11.524 | 8.539 | 0.912 | 0.613 | 0.300 | 0.755 | -4.505 | -4.508 | 1.227 | 0.761 | -301.859 |
| SoundTouch | 0.100 | 1771.649 | 0.045 | 80.000 | 1.000 | -0.058 | NaN | 9.009 | 9.522 | 9.531 | 8.787 | 15.219 | 10.875 | 0.613 | 10.262 | 1.000 | -0.013 | -0.520 | 1.764 | 0.662 | -429.569 |
| timestretch | 0.100 | 32.024 | 2.498 | 80.000 | 1.000 | -0.866 | NaN | 8.018 | 9.635 | 9.334 | 8.781 | 7.944 | 0.263 | 0.613 | -0.350 | 0.612 | -0.425 | -2.516 | 1.273 | 0.396 | 197.370 |

### Measurements at 0.250x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.250 | 38.211 | 0.837 | 32.000 | 1.000 | -1.704 | 300.000 | 7.042 | 6.329 | 5.944 | 5.350 | 8.317 | 11.688 | 1.531 | 10.156 | 1.000 | -0.193 | -1.932 | 1.176 | 1.024 | 46.440 |
| Rubber Band R3 | 0.250 | 13.060 | 2.450 | 32.000 | 1.000 | -0.287 | 232.200 | 5.942 | 6.021 | 6.173 | 7.725 | 7.235 | 1.719 | 1.531 | 0.188 | 0.939 | -3.502 | -3.558 | 1.069 | 0.671 | -116.100 |
| SoundTouch | 0.250 | 998.854 | 0.032 | 32.000 | 1.000 | -0.070 | NaN | 5.428 | 5.713 | 5.732 | 5.462 | 13.865 | 10.281 | 1.531 | 8.750 | 0.980 | 0.174 | -0.474 | 1.337 | 1.526 | -197.370 |
| timestretch | 0.250 | 19.393 | 1.650 | 32.000 | 1.000 | -0.668 | NaN | 6.315 | 6.684 | 6.336 | 6.153 | 8.089 | 0.625 | 1.531 | -0.906 | 0.796 | -1.222 | -2.525 | 1.166 | 0.247 | 34.830 |

### Measurements at 0.500x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.500 | 41.317 | 0.387 | 16.000 | 1.000 | -0.676 | 180.000 | 3.706 | 3.592 | 3.436 | 3.787 | 7.111 | 11.688 | 3.062 | 8.625 | 1.000 | -1.139 | -1.631 | 1.184 | 0.872 | 46.440 |
| Rubber Band R3 | 0.500 | 8.100 | 1.975 | 16.000 | 1.000 | -0.257 | 139.320 | 3.104 | 3.268 | 2.425 | 4.294 | 3.466 | 1.250 | 3.062 | -1.812 | 0.776 | -3.985 | -2.807 | 1.006 | 1.474 | -69.660 |
| SoundTouch | 0.500 | 1011.212 | 0.016 | 16.000 | 1.000 | -0.062 | NaN | 2.573 | 2.784 | 2.898 | 2.536 | 11.630 | 9.688 | 3.062 | 6.625 | 0.980 | -0.076 | -0.403 | 1.225 | 1.649 | -81.270 |
| timestretch | 0.500 | 29.202 | 0.548 | 16.000 | 1.000 | -0.279 | NaN | 3.606 | 3.364 | 3.217 | 3.730 | 7.484 | 2.125 | 3.062 | -0.938 | 0.857 | -2.813 | -2.340 | 0.908 | 0.296 | 11.610 |

### Measurements at 1.000x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 1.000 | 43.343 | 0.185 | 8.000 | 1.000 | -0.002 | 120.000 | 0.001 | 0.001 | 0.001 | 0.001 | 7.013 | 6.125 | 6.125 | 0.000 | 1.000 | 0.000 | -0.000 | 1.000 | 0.000 | 0.000 |
| Rubber Band R3 | 1.000 | 7.078 | 1.130 | 8.000 | 1.000 | -0.020 | 92.880 | 0.032 | 0.262 | 0.060 | 0.003 | 6.948 | 6.250 | 6.125 | 0.125 | 1.000 | -0.799 | 0.046 | 0.937 | 1.459 | -46.440 |
| SoundTouch | 1.000 | 474.159 | 0.017 | 8.000 | 1.000 | -0.002 | NaN | -0.000 | 0.000 | -0.000 | 0.000 | 7.012 | 6.125 | 6.125 | 0.000 | 1.000 | 0.000 | -0.000 | 1.000 | 0.000 | 0.000 |
| timestretch | 1.000 | 16.773 | 0.477 | 8.000 | 1.000 | 0.000 | NaN | -0.000 | -0.000 | -0.000 | -0.000 | 7.012 | 6.125 | 6.125 | 0.000 | 1.000 | -0.000 | -0.000 | 1.000 | 0.000 | 0.000 |

## Excerpt at 100.00 s (8.00 s long, RMS -16.8 dBFS, spectral centroid 450 Hz)

### Measurements at 0.100x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.100 | 38.951 | 2.054 | 80.000 | 1.000 | -4.377 | 660.000 | 10.154 | 11.458 | 9.216 | 7.892 | 14.883 | 12.800 | 0.438 | 12.363 | 1.000 | -0.159 | -2.700 | 1.132 | 4.059 | 92.880 |
| Rubber Band R3 | 0.100 | 13.043 | 6.134 | 80.000 | 1.000 | -0.404 | 510.839 | 8.647 | 11.142 | 10.963 | 10.849 | 10.467 | 1.350 | 0.438 | 0.913 | 0.943 | -1.836 | -3.896 | 1.014 | 7.274 | -220.590 |
| SoundTouch | 0.100 | 1640.988 | 0.049 | 80.000 | 1.000 | -0.110 | NaN | 8.987 | 9.299 | 9.056 | 8.793 | 14.692 | 11.787 | 0.438 | 11.350 | 1.000 | 0.683 | -0.740 | 0.901 | 6.030 | -580.499 |
| timestretch | 0.100 | 32.522 | 2.460 | 80.000 | 1.000 | -0.997 | NaN | 7.848 | 9.407 | 8.818 | 9.054 | 8.119 | 0.388 | 0.438 | -0.050 | 0.543 | 0.039 | -3.109 | 0.897 | 4.463 | 232.200 |

### Measurements at 0.250x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.250 | 38.099 | 0.840 | 32.000 | 1.000 | -1.832 | 300.000 | 5.887 | 6.251 | 5.940 | 5.778 | 8.802 | 12.219 | 1.094 | 11.125 | 1.000 | 0.929 | -2.027 | 0.885 | 3.939 | -23.220 |
| Rubber Band R3 | 0.250 | 13.003 | 2.461 | 32.000 | 1.000 | -0.334 | 232.200 | 5.330 | 6.725 | 6.786 | 6.297 | 6.989 | 1.344 | 1.094 | 0.250 | 1.000 | -1.895 | -3.307 | 0.884 | 7.073 | -92.880 |
| SoundTouch | 0.250 | 989.787 | 0.032 | 32.000 | 1.000 | -0.117 | NaN | 5.547 | 5.745 | 5.642 | 5.541 | 13.252 | 11.500 | 1.094 | 10.406 | 1.000 | 0.541 | -0.682 | 0.842 | 6.089 | -127.710 |
| timestretch | 0.250 | 19.218 | 1.665 | 32.000 | 1.000 | -0.748 | NaN | 5.589 | 6.284 | 6.270 | 5.828 | 9.343 | 0.656 | 1.094 | -0.438 | 0.800 | 0.991 | -2.175 | 1.098 | 3.744 | 81.270 |

### Measurements at 0.500x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 0.500 | 39.851 | 0.401 | 16.000 | 1.000 | -0.744 | 180.000 | 3.300 | 3.503 | 3.538 | 3.628 | 7.020 | 12.250 | 2.188 | 10.062 | 1.000 | -0.045 | -1.372 | 0.783 | 1.586 | 952.018 |
| Rubber Band R3 | 0.500 | 8.297 | 1.928 | 16.000 | 1.000 | -0.297 | 139.320 | 2.431 | 3.232 | 3.429 | 3.815 | 5.031 | 1.812 | 2.188 | -0.375 | 0.971 | -0.006 | -1.663 | 0.717 | 7.650 | -58.050 |
| SoundTouch | 0.500 | 643.989 | 0.025 | 16.000 | 1.000 | -0.120 | NaN | 2.521 | 2.868 | 2.791 | 2.661 | 10.651 | 11.688 | 2.188 | 9.500 | 1.000 | 0.498 | -0.535 | 0.901 | 6.057 | 905.578 |
| timestretch | 0.500 | 30.938 | 0.517 | 16.000 | 1.000 | -0.282 | NaN | 3.340 | 3.151 | 3.241 | 3.107 | 8.637 | 4.375 | 2.188 | 2.188 | 1.000 | 0.607 | -0.971 | 1.179 | 1.963 | 917.188 |

### Measurements at 1.000x

| engine | speed | realtime_factor (x) | render_time_s (s) | output_duration_s (s) | duration_ratio (out/(in/speed)) | level_gain_db (dB) | latency_ms (ms) | env_mod_bass_db (dB) | env_mod_lowmid_db (dB) | env_mod_mid_db (dB) | env_mod_high_db (dB) | env_mod_grain_db (dB) | onset_rate_out_per_s (1/s) | onset_rate_expected_per_s (1/s) | onset_peak_delta_per_s (1/s) | attack_kept (fraction) | transient_ratio_db (dB) | hpss_percussive_ratio_db (dB) | attack_slope_ratio (out/ref) | pre_onset_db (dB) | estimated_offset_ms (ms) | 
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 1.000 | 47.352 | 0.169 | 8.000 | 1.000 | -0.006 | 120.000 | 0.002 | 0.001 | 0.001 | 0.001 | 6.262 | 4.250 | 4.375 | -0.125 | 1.000 | -0.000 | 0.000 | 1.000 | 0.000 | 0.000 |
| Rubber Band R3 | 1.000 | 6.113 | 1.309 | 8.000 | 1.000 | 0.039 | 92.880 | 0.027 | 0.129 | 0.078 | 0.026 | 6.079 | 4.375 | 4.375 | 0.000 | 1.000 | 0.336 | -0.031 | 0.569 | 9.693 | 812.698 |
| SoundTouch | 1.000 | 641.612 | 0.012 | 8.000 | 1.000 | -0.002 | NaN | 0.000 | -0.000 | 0.000 | 0.000 | 6.260 | 4.250 | 4.375 | -0.125 | 1.000 | -0.001 | -0.001 | 1.000 | 0.001 | 0.000 |
| timestretch | 1.000 | 16.016 | 0.500 | 8.000 | 1.000 | -0.000 | NaN | -0.000 | -0.000 | -0.000 | -0.000 | 6.261 | 4.250 | 4.375 | -0.125 | 1.000 | 0.000 | 0.000 | 1.000 | 0.000 | 0.000 |

## Tone battery

Static error is the median F0 deviation from the nominal tone; warble RMS and p95 are the AC part of that deviation after a 0.3 Hz high-pass, in cents. The modulation peak is the strongest component of the deviation between 0.3 and 20 Hz.

### Tone battery at 0.100x (steady sines, 3 s)

| engine | tone Hz | static error (cents) | warble RMS (cents) | warble p95 (cents) | modulation peak (Hz) | coverage | realtime (x) |
|---|---|---|---|---|---|---|---|
| Signalsmith | 110 | 0.43 | 78.76 | 166.24 | 2.87 | 1.00 | 38.2 |
| Signalsmith | 440 | -0.64 | 20.27 | 43.19 | 0.96 | 1.00 | 39.1 |
| Signalsmith | 1760 | 0.09 | 4.77 | 10.88 | 2.33 | 1.00 | 38.1 |
| Rubber Band R3 | 110 | -0.01 | 6.37 | 4.27 | 11.00 | 0.99 | 14.6 |
| Rubber Band R3 | 440 | 0.00 | 6.87 | 3.15 | 0.30 | 0.99 | 14.6 |
| Rubber Band R3 | 1760 | 0.00 | 5.21 | 1.69 | 14.47 | 0.99 | 13.9 |
| SoundTouch | 110 | 0.01 | 45.18 | 14.38 | 1.46 | 1.00 | 1770.6 |
| SoundTouch | 440 | 0.06 | 4.04 | 3.04 | 12.19 | 1.00 | 1761.1 |
| SoundTouch | 1760 | 0.05 | 0.87 | 0.26 | 2.83 | 1.00 | 2019.9 |
| timestretch | 110 | -0.00 | 7.01 | 3.88 | 0.33 | 1.00 | 34.4 |
| timestretch | 440 | -0.00 | 3.91 | 2.93 | 0.33 | 1.00 | 36.3 |
| timestretch | 1760 | 0.00 | 2.51 | 1.71 | 0.33 | 1.00 | 33.2 |

### Tone battery at 0.250x (steady sines, 3 s)

| engine | tone Hz | static error (cents) | warble RMS (cents) | warble p95 (cents) | modulation peak (Hz) | coverage | realtime (x) |
|---|---|---|---|---|---|---|---|
| Signalsmith | 110 | 0.03 | 38.67 | 98.92 | 5.79 | 1.00 | 40.4 |
| Signalsmith | 440 | -0.01 | 10.29 | 26.29 | 5.65 | 1.00 | 40.1 |
| Signalsmith | 1760 | -0.00 | 2.22 | 4.49 | 4.66 | 1.00 | 39.4 |
| Rubber Band R3 | 110 | 0.00 | 9.32 | 0.24 | 10.89 | 1.00 | 14.0 |
| Rubber Band R3 | 440 | -0.00 | 7.12 | 2.54 | 0.30 | 1.00 | 14.4 |
| Rubber Band R3 | 1760 | -0.01 | 6.66 | 0.34 | 9.32 | 1.00 | 15.1 |
| SoundTouch | 110 | 0.01 | 13.27 | 3.41 | 2.85 | 1.00 | 1395.1 |
| SoundTouch | 440 | 0.01 | 0.99 | 0.38 | 4.87 | 1.00 | 1177.1 |
| SoundTouch | 1760 | 0.03 | 0.41 | 0.27 | 12.19 | 1.00 | 1530.4 |
| timestretch | 110 | 0.00 | 0.96 | 0.22 | 0.32 | 1.00 | 21.0 |
| timestretch | 440 | -0.00 | 2.49 | 0.62 | 0.32 | 1.00 | 22.1 |
| timestretch | 1760 | -0.00 | 1.64 | 0.41 | 0.32 | 1.00 | 17.7 |

### Tone battery at 0.500x (steady sines, 3 s)

| engine | tone Hz | static error (cents) | warble RMS (cents) | warble p95 (cents) | modulation peak (Hz) | coverage | realtime (x) |
|---|---|---|---|---|---|---|---|
| Signalsmith | 110 | 0.01 | 1.60 | 0.61 | 0.32 | 1.00 | 36.7 |
| Signalsmith | 440 | 0.00 | 0.44 | 0.17 | 0.32 | 1.00 | 39.6 |
| Signalsmith | 1760 | 0.00 | 0.09 | 0.03 | 0.32 | 1.00 | 39.7 |
| Rubber Band R3 | 110 | -0.00 | 14.55 | 4.72 | 0.34 | 1.00 | 9.3 |
| Rubber Band R3 | 440 | 0.00 | 3.19 | 0.99 | 0.34 | 1.00 | 9.0 |
| Rubber Band R3 | 1760 | -0.00 | 1.50 | 0.25 | 11.31 | 1.00 | 9.0 |
| SoundTouch | 110 | -0.00 | 1.11 | 1.67 | 5.91 | 1.00 | 1027.4 |
| SoundTouch | 440 | 0.02 | 0.15 | 0.32 | 5.11 | 1.00 | 845.6 |
| SoundTouch | 1760 | 0.01 | 0.10 | 0.21 | 5.57 | 1.00 | 1050.4 |
| timestretch | 110 | -0.00 | 0.67 | 0.14 | 0.32 | 1.00 | 17.0 |
| timestretch | 440 | -0.00 | 1.25 | 0.19 | 0.34 | 1.00 | 32.3 |
| timestretch | 1760 | -1.38 | 0.23 | 0.04 | 0.34 | 1.00 | 29.3 |

### Tone battery at 1.000x (steady sines, 3 s)

| engine | tone Hz | static error (cents) | warble RMS (cents) | warble p95 (cents) | modulation peak (Hz) | coverage | realtime (x) |
|---|---|---|---|---|---|---|---|
| Signalsmith | 110 | 0.00 | 0.03 | 0.01 | 0.34 | 1.00 | 47.9 |
| Signalsmith | 440 | 0.00 | 0.01 | 0.00 | 0.34 | 1.00 | 46.6 |
| Signalsmith | 1760 | -0.00 | 0.00 | 0.00 | 0.34 | 1.00 | 42.8 |
| Rubber Band R3 | 110 | 0.00 | 0.76 | 0.13 | 0.34 | 1.00 | 7.6 |
| Rubber Band R3 | 440 | 0.00 | 0.05 | 0.01 | 0.34 | 1.00 | 7.4 |
| Rubber Band R3 | 1760 | 0.00 | 0.01 | 0.00 | 0.34 | 1.00 | 7.5 |
| SoundTouch | 110 | 0.00 | 0.00 | 0.00 | 15.35 | 1.00 | 633.1 |
| SoundTouch | 440 | 0.00 | 0.00 | 0.00 | 18.67 | 1.00 | 635.2 |
| SoundTouch | 1760 | -0.00 | 0.01 | 0.00 | 0.34 | 1.00 | 655.6 |
| timestretch | 110 | -0.00 | 0.00 | 0.00 | 4.84 | 1.00 | 16.1 |
| timestretch | 440 | 0.00 | 0.00 | 0.00 | 18.67 | 1.00 | 14.0 |
| timestretch | 1760 | 0.00 | 0.00 | 0.00 | 0.50 | 1.00 | 17.5 |
