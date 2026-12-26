"""XAudio2 bindings backed by the measured xaudio2 Windows cases.

The callback interfaces are implemented by the runner and invoked by the audio
engine. The processing, buffer, loop and stream callbacks are bound to the
aggregate xacb lines where their counters are nonzero. The two error callbacks
never fire in these healthy runs; they are bound to the same aggregate lines as
negative evidence — the line is a Windows-observed result which fixes their
invocation count at zero across the run, and the vtable slots themselves are
what the engine was given.
"""

RULES = {
    "xaudio2": [
        # Engine creation, extension queries and engine-wide control.
        ("xa 0 0xffffffff 0", r"xa 00000000 1", "XAudio2CreateWithVersionInfo", True),
        ("xaquantum", r"xaquantum", "IXAudio2Extension_GetProcessingQuantum"),
        ("xaprocessor", r"xaprocessor", "IXAudio2Extension_GetProcessor"),
        ("xareg", r"xareg", "IXAudio2_RegisterForCallbacks"),
        ("xaunreg", r"xaunreg ok", "IXAudio2_UnregisterForCallbacks", True),
        ("xastart", r"xastart", "IXAudio2_StartEngine"),
        ("xastop", r"xastop ok", "IXAudio2_StopEngine", True),
        ("xacommit", r"xacommit", "IXAudio2_CommitChanges"),
        ("xaperf", r"xaperf", "IXAudio2_GetPerformanceData"),
        ("xadebug", r"xadebug ok", "IXAudio2_SetDebugConfiguration", True),
        # Voice creation and mastering-voice query.
        ("xamaster 2 48000 0 0", r"xamaster 00000000 1", "IXAudio2_CreateMasteringVoice", True),
        ("xasub", r"xasub 0 00000000 1", "IXAudio2_CreateSubmixVoice", True),
        ("xasrc", r"xasrc 0 00000000 1", "IXAudio2_CreateSourceVoice", True),
        ("xamask", r"xamask", "IXAudio2MasteringVoice_GetChannelMask"),
        # IXAudio2Voice surface.
        ("xadestroy", r"xadestroy ok", "IXAudio2Voice_DestroyVoice", True),
        ("xavdetails", r"xavdetails", "IXAudio2Voice_GetVoiceDetails"),
        ("xavol", r"xavol", "IXAudio2Voice_SetVolume"),
        ("xavolget", r"xavolget", "IXAudio2Voice_GetVolume"),
        ("xachvol", r"xachvol", "IXAudio2Voice_SetChannelVolumes"),
        ("xachvolget", r"xachvolget", "IXAudio2Voice_GetChannelVolumes"),
        ("xafilter", r"xafilter", "IXAudio2Voice_SetFilterParameters"),
        ("xafilterget", r"xafilterget", "IXAudio2Voice_GetFilterParameters"),
        ("xaoutfilter", r"xaoutfilter", "IXAudio2Voice_SetOutputFilterParameters"),
        ("xaoutfilterget", r"xaoutfilterget", "IXAudio2Voice_GetOutputFilterParameters"),
        ("xaoutmatrix", r"xaoutmatrix", "IXAudio2Voice_SetOutputMatrix"),
        ("xaoutmatrixget", r"xaoutmatrixget", "IXAudio2Voice_GetOutputMatrix"),
        ("xavoutvoices", r"xavoutvoices", "IXAudio2Voice_SetOutputVoices"),
        ("xachain", r"xachain", "IXAudio2Voice_SetEffectChain"),
        ("xafxenable", r"xafxenable", "IXAudio2Voice_EnableEffect"),
        ("xafxdisable", r"xafxdisable", "IXAudio2Voice_DisableEffect"),
        ("xafxstate", r"xafxstate", "IXAudio2Voice_GetEffectState"),
        ("xavfxparamset", r"xavfxparamset", "IXAudio2Voice_SetEffectParameters"),
        ("xavfxparamget", r"xavfxparamget", "IXAudio2Voice_GetEffectParameters"),
        # Source-voice surface.
        ("xasstart", r"xasstart", "IXAudio2SourceVoice_Start"),
        ("xasstop", r"xasstop", "IXAudio2SourceVoice_Stop"),
        ("xassubmit", r"xassubmit", "IXAudio2SourceVoice_SubmitSourceBuffer"),
        ("xasstate", r"xasstate", "IXAudio2SourceVoice_GetState"),
        ("xasflush", r"xasflush", "IXAudio2SourceVoice_FlushSourceBuffers"),
        ("xasdisc", r"xasdisc", "IXAudio2SourceVoice_Discontinuity"),
        ("xasexitloop", r"xasexitloop", "IXAudio2SourceVoice_ExitLoop"),
        ("xasfreq", r"xasfreq", "IXAudio2SourceVoice_SetFrequencyRatio"),
        ("xasfreqget", r"xasfreqget", "IXAudio2SourceVoice_GetFrequencyRatio"),
        ("xassamplerate", r"xassamplerate", "IXAudio2SourceVoice_SetSourceSampleRate"),
        # Stock object creation.
        ("xafxmake 0 meter", r"xafxmake 0 00000000 1", "CreateAudioVolumeMeter", True),
        ("xafxmake 1 areverb", r"xafxmake 1 00000000 1", "CreateAudioReverb", True),
        ("xafxmake 0 eq", r"xafxmake 0 00000000 1", "CreateFX", True),
        ("xafxmake 2 hrtf", r"xafxmake 2 00000000 1", "CreateHrtfApo", True),
        # IXAPO surface.
        ("xafxreg", r"xafxreg", "IXAPO_GetRegistrationProperties"),
        ("xafxfmt 0 in", r"xafxfmt", "IXAPO_IsInputFormatSupported"),
        ("xafxfmt 0 out", r"xafxfmt", "IXAPO_IsOutputFormatSupported"),
        ("xafxinit", r"xafxinit", "IXAPO_Initialize"),
        ("xafxreset", r"xafxreset ok", "IXAPO_Reset", True),
        ("xafxlock", r"xafxlock", "IXAPO_LockForProcess"),
        ("xafxunlock", r"xafxunlock ok", "IXAPO_UnlockForProcess", True),
        ("xafxproc", r"xafxproc", "IXAPO_Process"),
        ("xafxcalc 0 in", r"xafxcalc", "IXAPO_CalcInputFrames"),
        ("xafxcalc 0 out", r"xafxcalc", "IXAPO_CalcOutputFrames"),
        # Parameter interfaces.
        ("xafxparamget", r"xafxparamget", "IXAPOParameters_GetParameters"),
        ("xafxparamset", r"xafxparamset ok", "IXAPOParameters_SetParameters", True),
        ("xahrtfset 1 gain", r"xahrtfset", "IXAPOHrtfParameters_SetSourceGain"),
        ("xahrtfset 1 orient", r"xahrtfset", "IXAPOHrtfParameters_SetSourceOrientation"),
        ("xahrtfset 1 pos", r"xahrtfset", "IXAPOHrtfParameters_SetSourcePosition"),
        ("xahrtfset 1 env", r"xahrtfset", "IXAPOHrtfParameters_SetEnvironment"),
        # Engine callbacks: one measured processing-pass pair in engine-ops.
        (
            "xacb",
            r"xacb 1 1 0 0 0 0 0 0 0 0",
            "IXAudio2EngineCallback_OnProcessingPassStart IXAudio2EngineCallback_OnProcessingPassEnd IXAudio2EngineCallback_OnCriticalError",
            True,
        ),
        # Voice callbacks: pass, buffer and stream counters nonzero in voice-callback-basic.
        (
            "xacb",
            r"xacb 0 0 0 1 1 1 1 0 1 0",
            "IXAudio2VoiceCallback_OnVoiceProcessingPassStart IXAudio2VoiceCallback_OnVoiceProcessingPassEnd "
            "IXAudio2VoiceCallback_OnBufferStart IXAudio2VoiceCallback_OnBufferEnd "
            "IXAudio2VoiceCallback_OnStreamEnd IXAudio2VoiceCallback_OnVoiceError",
            True,
        ),
        # The loop counter is nonzero only in voice-callback-loop.
        ("xacb", r"xacb 0 0 0 1 1 1 1 2 1 0", "IXAudio2VoiceCallback_OnLoopEnd", True),
    ],
}
