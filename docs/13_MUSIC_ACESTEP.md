# ACE-Step 1.5 Integration

> Status: Baseline specification  
> Last verified: 2026-07-06  
> Project: LocalCreator Studio

## Architecture

Run ACE-Step in an isolated environment and communicate through its local API adapter. Do not install ACE-Step dependencies inside ComfyUI Python.

## MVP inputs

- song/style description
- lyrics
- instrumental toggle
- duration
- language
- seed
- model/quality preset
- number of candidates
- output format

## MVP outputs

Audio file, generation metadata, optional lyrics text, waveform preview data, and engine logs with secrets removed.

## Job behavior

Music generation participates in the global GPU queue. Audio preview and metadata parsing may run concurrently on CPU after the GPU phase.

## Phase 2

Reference audio, cover, repaint, vocal-to-BGM, audio analysis, LRC timing, and training are separate capabilities and require new acceptance tests and license review.
