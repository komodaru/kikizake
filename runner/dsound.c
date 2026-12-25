#include "core.h"
#include <dsound.h>
#ifndef DSBCAPS_CTRLALL
#define DSBCAPS_CTRLALL 0x000001F0
#endif
#ifndef WAVE_FORMAT_IEEE_FLOAT
#define WAVE_FORMAT_IEEE_FLOAT 3
#endif
#ifndef IDirectSoundFXI3DL2Reverb_SetQuality
#define IDirectSoundFXI3DL2Reverb_SetQuality(p,a) (p)->lpVtbl->SetQuality(p,a)
#define IDirectSoundFXI3DL2Reverb_GetQuality(p,a) (p)->lpVtbl->GetQuality(p,a)
#endif

/* DirectSound and DirectSoundCapture, loaded when a case first asks for them. Every call
 * prints its HRESULT: one case file measures successful emulation and a machine with no
 * audio device alike. Floats in output are their IEEE bit patterns. */

#define DS_SLOTS 8
#define DS_CAP_SLOTS 4
#define KZGUID(a,b,c,d0,d1,d2,d3,d4,d5,d6,d7) { a, b, c, { d0, d1, d2, d3, d4, d5, d6, d7 } }
static const GUID KZ_IID_IDirectSoundBuffer8=KZGUID(0x6825a449,0x7524,0x4d82,0x92,0x0f,0x50,0xe3,0x6a,0xb3,0xab,0x1e);
static const GUID KZ_IID_IDirectSoundNotify=KZGUID(0xb0210783,0x89cd,0x11d0,0xaf,0x08,0x00,0xa0,0xc9,0x25,0xcd,0x16);
static const GUID KZ_IID_IDirectSound3DListener=KZGUID(0x279afa84,0x4981,0x11ce,0xa5,0x21,0x00,0x20,0xaf,0x0b,0xe5,0x60);
static const GUID KZ_IID_IDirectSound3DBuffer=KZGUID(0x279afa86,0x4981,0x11ce,0xa5,0x21,0x00,0x20,0xaf,0x0b,0xe5,0x60);
static const GUID KZ_IID_IDirectSoundCaptureBuffer8=KZGUID(0x00990df4,0x0dbb,0x4872,0x83,0x3e,0x6d,0x30,0x3e,0x80,0xae,0xb6);
static const GUID KZ_DSDEVID_DefaultPlayback=KZGUID(0xdef00000,0x9c6d,0x47ed,0xaa,0xf1,0x4d,0xda,0x8f,0x2b,0x5c,0x03);
static const GUID KZ_DSDEVID_DefaultCapture=KZGUID(0xdef00001,0x9c6d,0x47ed,0xaa,0xf1,0x4d,0xda,0x8f,0x2b,0x5c,0x03);
static const GUID KZ_DSDEVID_DefaultVoicePlayback=KZGUID(0xdef00002,0x9c6d,0x47ed,0xaa,0xf1,0x4d,0xda,0x8f,0x2b,0x5c,0x03);
static const GUID KZ_DSDEVID_DefaultVoiceCapture=KZGUID(0xdef00003,0x9c6d,0x47ed,0xaa,0xf1,0x4d,0xda,0x8f,0x2b,0x5c,0x03);
static const GUID KZ_DSFX_GARGLE=KZGUID(0xdafd8210,0x5711,0x4b91,0x9f,0xe3,0xf7,0x5b,0x7a,0xe2,0x79,0xbf);
static const GUID KZ_DSFX_CHORUS=KZGUID(0xefe6629c,0x81f7,0x4281,0xbd,0x91,0xc9,0xd6,0x04,0xa9,0x5a,0xf6);
static const GUID KZ_DSFX_FLANGER=KZGUID(0xefca3d92,0xdfd8,0x4672,0xa6,0x03,0x74,0x20,0x89,0x4b,0xad,0x98);
static const GUID KZ_DSFX_ECHO=KZGUID(0xef3e932c,0xd40b,0x4f51,0x8c,0xcf,0x3f,0x98,0xf1,0xb2,0x9d,0x5d);
static const GUID KZ_DSFX_DISTORTION=KZGUID(0xef114c90,0xcd1d,0x484e,0x96,0xe5,0x09,0xcf,0xaf,0x91,0x2a,0x21);
static const GUID KZ_DSFX_COMPRESSOR=KZGUID(0xef011f79,0x4000,0x406d,0x87,0xaf,0xbf,0xfb,0x3f,0xc3,0x9d,0x57);
static const GUID KZ_DSFX_PARAMEQ=KZGUID(0x120ced89,0x3bf4,0x4173,0xa1,0x32,0x3c,0xb4,0x06,0xcf,0x32,0x31);
static const GUID KZ_DSFX_I3DL2REVERB=KZGUID(0xef985e71,0xd5c7,0x42d4,0xba,0x4d,0x2d,0x07,0x3e,0x2e,0x96,0xf4);
static const GUID KZ_DSFX_WAVESREVERB=KZGUID(0x87fc0268,0x9a55,0x4360,0x95,0xaa,0x00,0x4a,0x1d,0x9d,0xe2,0x6c);
static const GUID KZ_DSCFX_CLASS_AEC=KZGUID(0xbf963d80,0xc559,0x11d0,0x8a,0x2b,0x00,0xa0,0xc9,0x25,0x5a,0xc1);
static const GUID KZ_DSCFX_CLASS_NS=KZGUID(0xe07f903f,0x62fd,0x4e60,0x8c,0xdd,0xde,0xa7,0x23,0x66,0x65,0xb5);
static const GUID KZ_DSCFX_MS_AEC=KZGUID(0xcdebb919,0x379a,0x488a,0x87,0x65,0xf5,0x3c,0xfd,0x36,0xde,0x40);
static const GUID KZ_DSCFX_MS_NS=KZGUID(0x11c5c73b,0x66e9,0x4ba1,0xa0,0xba,0xe8,0x14,0xc6,0xee,0xd9,0x2d);
static const GUID KZ_CFXIID_AEC=KZGUID(0xad74143d,0x903d,0x4ab7,0x80,0x66,0x28,0xd3,0x63,0x03,0x6d,0x65);
static const GUID KZ_CFXIID_NS=KZGUID(0xde81a62c,0x5460,0x11d1,0x8e,0x06,0x00,0xa0,0xc9,0x25,0x5a,0xc1);
static const GUID KZ_FXIID_GARGLE=KZGUID(0xd616f352,0xd622,0x11ce,0xaa,0xc5,0x00,0x20,0xaf,0x0b,0x99,0xa3);
static const GUID KZ_FXIID_CHORUS=KZGUID(0x880842e3,0x145f,0x43e6,0xa9,0x34,0xa7,0x18,0x06,0xe5,0x05,0x47);
static const GUID KZ_FXIID_FLANGER=KZGUID(0x903e9878,0x2c92,0x4072,0x9b,0x2c,0xea,0x68,0xf5,0x39,0x67,0x83);
static const GUID KZ_FXIID_ECHO=KZGUID(0x8bd28edf,0x50db,0x4e92,0xa2,0xbd,0x44,0x54,0x88,0xd1,0xed,0x42);
static const GUID KZ_FXIID_DISTORTION=KZGUID(0x8ecf4326,0x455f,0x4d8b,0xbd,0xa9,0x8d,0x5d,0x3e,0x9e,0x3e,0x0b);
static const GUID KZ_FXIID_COMPRESSOR=KZGUID(0x4bbd1154,0x62f6,0x4e2c,0xa1,0x5c,0xd3,0xb6,0xc4,0x17,0xf7,0xa0);
static const GUID KZ_FXIID_PARAMEQ=KZGUID(0xc03ca9fe,0xfe90,0x4204,0x80,0x78,0x82,0x33,0x4c,0xd1,0x77,0xda);
static const GUID KZ_FXIID_I3DL2REVERB=KZGUID(0x4b166a6a,0x0d66,0x43f3,0x80,0xe3,0xee,0x62,0x80,0xde,0xe1,0xa4);
static const GUID KZ_FXIID_WAVESREVERB=KZGUID(0x46858c3a,0x0dc6,0x45e3,0xb7,0x60,0xd4,0xee,0xf1,0x6c,0xb3,0x25);

typedef struct {
    IDirectSoundBuffer *b;
    IDirectSoundBuffer8 *b8;
    void *lock1, *lock2;
    DWORD lockn1, lockn2;
    int locked;
} DsBuf;
typedef struct {
    IDirectSoundCaptureBuffer *b;
    IDirectSoundCaptureBuffer8 *b8;
    void *lock1, *lock2;
    DWORD lockn1, lockn2;
    int locked;
} DsCapBuf;

typedef struct KzCapBuf8Vtbl {
    HRESULT (WINAPI *QueryInterface)(void *, REFIID, void **);
    ULONG (WINAPI *AddRef)(void *);
    ULONG (WINAPI *Release)(void *);
    HRESULT (WINAPI *GetCaps)(void *, void *);
    HRESULT (WINAPI *GetCurrentPosition)(void *, DWORD *, DWORD *);
    HRESULT (WINAPI *GetFormat)(void *, WAVEFORMATEX *, DWORD, DWORD *);
    HRESULT (WINAPI *GetStatus)(void *, DWORD *);
    HRESULT (WINAPI *Initialize)(void *, IDirectSoundCapture *, LPCDSCBUFFERDESC);
    HRESULT (WINAPI *Lock)(void *, DWORD, DWORD, void **, DWORD *, void **, DWORD *, DWORD);
    HRESULT (WINAPI *Start)(void *, DWORD);
    HRESULT (WINAPI *Stop)(void *);
    HRESULT (WINAPI *Unlock)(void *, void *, DWORD, void *, DWORD);
    HRESULT (WINAPI *GetObjectInPath)(void *, REFGUID, DWORD, REFGUID, void **);
    HRESULT (WINAPI *GetFXStatus)(void *, DWORD, DWORD *);
} KzCapBuf8Vtbl;
typedef struct KzCapBuf8Object { KzCapBuf8Vtbl *lpVtbl; } KzCapBuf8Object;
static HRESULT capbuf8_fxstatus(IDirectSoundCaptureBuffer8 *p,DWORD n,DWORD *r) {
    return ((KzCapBuf8Object *)p)->lpVtbl->GetFXStatus((KzCapBuf8Object *)p,n,r);
}

static HMODULE dsmod;
static IDirectSound *dsdev;
static IDirectSound8 *dsdev8;
static int ds8;
static IDirectSoundCapture *capdev;
static int cap8;
static DsBuf bufs[DS_SLOTS];
static DsCapBuf capbufs[DS_CAP_SLOTS];
static HWND dswindow;
static HRESULT (WINAPI *p_DirectSoundCreate)(LPCGUID, IDirectSound **, LPUNKNOWN);
static HRESULT (WINAPI *p_DirectSoundCreate8)(LPCGUID, IDirectSound8 **, LPUNKNOWN);
static HRESULT (WINAPI *p_DirectSoundEnumerateA)(LPDSENUMCALLBACKA, LPVOID);
static HRESULT (WINAPI *p_DirectSoundEnumerateW)(LPDSENUMCALLBACKW, LPVOID);
static HRESULT (WINAPI *p_DirectSoundCaptureCreate)(LPCGUID, IDirectSoundCapture **, LPUNKNOWN);
static HRESULT (WINAPI *p_DirectSoundCaptureCreate8)(LPCGUID, IDirectSoundCapture **, LPUNKNOWN);
static HRESULT (WINAPI *p_DirectSoundCaptureEnumerateA)(LPDSENUMCALLBACKA, LPVOID);
static HRESULT (WINAPI *p_DirectSoundCaptureEnumerateW)(LPDSENUMCALLBACKW, LPVOID);
static HRESULT (WINAPI *p_DirectSoundFullDuplexCreate)(LPCGUID, LPCGUID, LPCDSCBUFFERDESC, LPCDSBUFFERDESC, HWND, DWORD, IDirectSoundFullDuplex **, IDirectSoundCaptureBuffer8 **, IDirectSoundBuffer8 **, LPUNKNOWN);
static HRESULT (WINAPI *p_GetDeviceID)(LPCGUID, LPGUID);

static void ds_load(void) {
    if (dsmod) return;
    dsmod = LoadLibraryA("dsound.dll");
    if (!dsmod) return;
    p_DirectSoundCreate=(void *)GetProcAddress(dsmod,"DirectSoundCreate");
    p_DirectSoundCreate8=(void *)GetProcAddress(dsmod,"DirectSoundCreate8");
    p_DirectSoundEnumerateA=(void *)GetProcAddress(dsmod,"DirectSoundEnumerateA");
    p_DirectSoundEnumerateW=(void *)GetProcAddress(dsmod,"DirectSoundEnumerateW");
    p_DirectSoundCaptureCreate=(void *)GetProcAddress(dsmod,"DirectSoundCaptureCreate");
    p_DirectSoundCaptureCreate8=(void *)GetProcAddress(dsmod,"DirectSoundCaptureCreate8");
    p_DirectSoundCaptureEnumerateA=(void *)GetProcAddress(dsmod,"DirectSoundCaptureEnumerateA");
    p_DirectSoundCaptureEnumerateW=(void *)GetProcAddress(dsmod,"DirectSoundCaptureEnumerateW");
    p_DirectSoundFullDuplexCreate=(void *)GetProcAddress(dsmod,"DirectSoundFullDuplexCreate");
    p_GetDeviceID=(void *)GetProcAddress(dsmod,"GetDeviceID");
}

static void free_buf(int i) {
    if (bufs[i].b8) IDirectSoundBuffer8_Release(bufs[i].b8);
    if (bufs[i].b) IDirectSoundBuffer_Release(bufs[i].b);
    memset(&bufs[i], 0, sizeof bufs[i]);
}
static void free_capbuf(int i) {
    if (capbufs[i].b8) IDirectSoundCaptureBuffer8_Release(capbufs[i].b8);
    if (capbufs[i].b) IDirectSoundCaptureBuffer_Release(capbufs[i].b);
    memset(&capbufs[i], 0, sizeof capbufs[i]);
}
static void dsound_reset(void) {
    for (int i=DS_SLOTS-1;i>=0;i--) free_buf(i);
    for (int i=DS_CAP_SLOTS-1;i>=0;i--) free_capbuf(i);
    if (dsdev) IDirectSound_Release(dsdev);
    if (capdev) IDirectSoundCapture_Release(capdev);
    dsdev=NULL; dsdev8=NULL; ds8=0; capdev=NULL; cap8=0;
}
static int skipline=-1;
static int gone(void) { return bad || skipline==lineno; }
static void skip(const char *what) {
    if (skipline!=lineno) out("%s\n",what);
    skipline=lineno;
}
static DsBuf *ds_slot(int i) {
    long s=num(i);
    if (bad || s<0 || s>=DS_SLOTS) { bad=1; return NULL; }
    if (!bufs[s].b) skip("noslot");
    return &bufs[s];
}
static DsCapBuf *cap_slot(int i) {
    long s=num(i);
    if (bad || s<0 || s>=DS_CAP_SLOTS) { bad=1; return NULL; }
    if (!capbufs[s].b) skip("nocapbuf");
    return &capbufs[s];
}
static unsigned dsflags_token(const char *t,int *ok) {
    static const struct { const char *n; DWORD f; } flags[]={
        {"primary",DSBCAPS_PRIMARYBUFFER},{"static",DSBCAPS_STATIC},{"lochw",DSBCAPS_LOCHARDWARE},{"locsw",DSBCAPS_LOCSOFTWARE},
        {"ctrl3d",DSBCAPS_CTRL3D},{"freq",DSBCAPS_CTRLFREQUENCY},{"pan",DSBCAPS_CTRLPAN},{"vol",DSBCAPS_CTRLVOLUME},
        {"posnotify",DSBCAPS_CTRLPOSITIONNOTIFY},{"fx",DSBCAPS_CTRLFX},{"ctrlall",DSBCAPS_CTRLALL},{"sticky",DSBCAPS_STICKYFOCUS},
        {"global",DSBCAPS_GLOBALFOCUS},{"pos2",DSBCAPS_GETCURRENTPOSITION2},{"mute3d",DSBCAPS_MUTE3DATMAXDISTANCE},{"defer",DSBCAPS_LOCDEFER},
    };
    for (unsigned k=0;k<sizeof flags/sizeof *flags;k++) if (!strcmp(t,flags[k].n)) return flags[k].f;
    if (t[0]=='x') {
        char *e;
        unsigned long v=strtoul(t+1,&e,16);
        if (t[1] && !*e) return (DWORD)v;
    }
    *ok=0;
    return 0;
}
/* pcm8m8 pcm8s44 pcm16m22 pcm16s44 pcm16s48 float32s44 badtag badalign none */
static int ds_wave_format(const char *name,WAVEFORMATEX *w) {
    struct fmt { const char *n; unsigned short tag,ch,align,bits; unsigned long hz; };
    static const struct fmt f[]={
        {"pcm8m8",WAVE_FORMAT_PCM,1,1,8,8000},{"pcm8s44",WAVE_FORMAT_PCM,2,2,8,44100},
        {"pcm16m22",WAVE_FORMAT_PCM,1,2,16,22050},{"pcm16s44",WAVE_FORMAT_PCM,2,4,16,44100},
        {"pcm16s48",WAVE_FORMAT_PCM,2,4,16,48000},{"float32s44",WAVE_FORMAT_IEEE_FLOAT,2,8,32,44100},
        {"badtag",0x55aa,2,4,16,44100},{"badalign",WAVE_FORMAT_PCM,2,3,16,44100},
    };
    memset(w,0,sizeof *w);
    if (!strcmp(name,"none")) return 0;
    for (unsigned k=0;k<sizeof f/sizeof *f;k++) if (!strcmp(name,f[k].n)) {
        w->wFormatTag=f[k].tag; w->nChannels=f[k].ch; w->nSamplesPerSec=f[k].hz;
        w->nBlockAlign=f[k].align; w->wBitsPerSample=f[k].bits; w->nAvgBytesPerSec=w->nSamplesPerSec*w->nBlockAlign;
        return 1;
    }
    bad=1;
    return 0;
}
static void print_wave(const WAVEFORMATEX *w) {
    out("%04x %u %lu %lu %u %u %u",w->wFormatTag,w->nChannels,w->nSamplesPerSec,w->nAvgBytesPerSec,w->nBlockAlign,w->wBitsPerSample,w->cbSize);
}
static void print_bytes_prefix(const unsigned char *p,DWORD n) {
    DWORD m=n<16?n:16;
    for (DWORD k=0;k<m;k++) out("%02x",p?p[k]:0);
    if (!n) out("-");
}
static void print_words(const void *p,int bytes) {
    const unsigned char *b=p;
    for (int k=0;k<bytes;k+=4) {
        unsigned v=(unsigned)b[k]|(unsigned)b[k+1]<<8|(unsigned)b[k+2]<<16|(unsigned)b[k+3]<<24;
        out(" %08x",v);
    }
}
static float bits_float(unsigned long v) { union { unsigned long u; float f; } x; x.u=v; return x.f; }
static void print_vec(const D3DVECTOR *v) {
    union { float f; unsigned u; } x,y,z;
    x.f=v->x; y.f=v->y; z.f=v->z;
    out(" %08x %08x %08x",x.u,y.u,z.u);
}

static void op_ds(void) {
    ds_load();
    for (int i=DS_SLOTS-1;i>=0;i--) free_buf(i);
    if (dsdev) IDirectSound_Release(dsdev);
    dsdev=NULL; dsdev8=NULL; ds8=0;
    int eight=is(0,"ds8");
    if (!dsmod || (eight && !p_DirectSoundCreate8) || (!eight && !p_DirectSoundCreate)) { out("ds none\n"); return; }
    HRESULT hr;
    if (eight) { hr=p_DirectSoundCreate8(NULL,&dsdev8,NULL); dsdev=(IDirectSound *)dsdev8; }
    else hr=p_DirectSoundCreate(NULL,&dsdev,NULL);
    ds8=eight && SUCCEEDED(hr);
    out("ds %08lx\n",hr);
    if (FAILED(hr)) { dsdev=NULL; dsdev8=NULL; ds8=0; }
}
static void op_dscoop(void) {
    long level=num(1);
    if (bad) return;
    if (!dsdev) { out("nodev\n"); return; }
    if (!dswindow) dswindow=kz_window();
    HRESULT hr=ds8?IDirectSound8_SetCooperativeLevel(dsdev8,dswindow,(DWORD)level):IDirectSound_SetCooperativeLevel(dsdev,dswindow,(DWORD)level);
    out("coop %08lx\n",hr);
}
static void op_dscaps(void) {
    if (!dsdev) { out("nodev\n"); return; }
    DSCAPS c;
    memset(&c,0xcc,sizeof c); c.dwSize=sizeof c;
    HRESULT hr=ds8?IDirectSound8_GetCaps(dsdev8,&c):IDirectSound_GetCaps(dsdev,&c);
    out("caps %08lx\n",hr);
}
static void op_dscompact(void) {
    if (!dsdev) { out("nodev\n"); return; }
    HRESULT hr=ds8?IDirectSound8_Compact(dsdev8):IDirectSound_Compact(dsdev);
    out("compact %08lx\n",hr);
}
static void op_dsspeaker(void) {
    if (!dsdev) { out("nodev\n"); return; }
    DWORD v=0xcccccccc;
    HRESULT hr=ds8?IDirectSound8_GetSpeakerConfig(dsdev8,&v):IDirectSound_GetSpeakerConfig(dsdev,&v);
    (void)v; out("speaker %08lx\n",hr);
}
static void op_dsspeakerset(void) {
    unsigned long v=(unsigned long)num(1);
    if (bad) return;
    if (!dsdev) { out("nodev\n"); return; }
    HRESULT hr=ds8?IDirectSound8_SetSpeakerConfig(dsdev8,v):IDirectSound_SetSpeakerConfig(dsdev,v);
    out("speakerset %08lx\n",hr);
}
static void op_dsinit(void) {
    if (!dsdev) { out("nodev\n"); return; }
    HRESULT hr=ds8?IDirectSound8_Initialize(dsdev8,NULL):IDirectSound_Initialize(dsdev,NULL);
    out("dsinit %08lx\n",hr);
}
static void op_dsverify(void) {
    if (!dsdev) { out("nodev\n"); return; }
    if (!ds8) { out("nods8\n"); return; }
    DWORD v=0xcccccccc;
    HRESULT hr=IDirectSound8_VerifyCertification(dsdev8,&v);
    out("verify %08lx %08lx\n",hr,v);
}
typedef struct { int seen,nullguid; } DsEnumFirst;
static BOOL CALLBACK ds_enum_first_a(LPGUID g,LPCSTR desc,LPCSTR module,LPVOID ctx) {
    DsEnumFirst *e=ctx; (void)desc; (void)module;
    e->seen=1; e->nullguid=!g;
    return FALSE;
}
static BOOL CALLBACK ds_enum_first_w(LPGUID g,LPCWSTR desc,LPCWSTR module,LPVOID ctx) {
    DsEnumFirst *e=ctx; (void)desc; (void)module;
    e->seen=1; e->nullguid=!g;
    return FALSE;
}
static void op_dsenum(void) {
    ds_load();
    int wide=is(0,"dsenumw");
    if (!dsmod || (wide&&!p_DirectSoundEnumerateW) || (!wide&&!p_DirectSoundEnumerateA)) { out("enum none\n"); return; }
    DsEnumFirst e={0,0};
    HRESULT hr=wide?p_DirectSoundEnumerateW(ds_enum_first_w,&e):p_DirectSoundEnumerateA(ds_enum_first_a,&e);
    out("enum %08lx %d %d\n",hr,e.seen,e.nullguid);
}
static void op_dscenum(void) {
    ds_load();
    int wide=is(0,"dscenumw");
    if (!dsmod || (wide&&!p_DirectSoundCaptureEnumerateW) || (!wide&&!p_DirectSoundCaptureEnumerateA)) { out("cenum none\n"); return; }
    DsEnumFirst e={0,0};
    HRESULT hr=wide?p_DirectSoundCaptureEnumerateW(ds_enum_first_w,&e):p_DirectSoundCaptureEnumerateA(ds_enum_first_a,&e);
    out("cenum %08lx %d %d\n",hr,e.seen,e.nullguid);
}
static void op_dsdeviceid(void) {
    ds_load();
    if (!dsmod || !p_GetDeviceID) { out("deviceid none\n"); return; }
    const GUID *in=&KZ_DSDEVID_DefaultPlayback;
    if (is(1,"capture")) in=&KZ_DSDEVID_DefaultCapture;
    else if (is(1,"voiceplayback")) in=&KZ_DSDEVID_DefaultVoicePlayback;
    else if (is(1,"voicecapture")) in=&KZ_DSDEVID_DefaultVoiceCapture;
    else if (is(1,"zero")) { static const GUID z; in=&z; }
    else if (is(1,"null")) in=NULL;
    else if (!is(1,"playback")) { bad=1; return; }
    GUID outid,before;
    memset(&outid,0xcc,sizeof outid);
    memcpy(&before,&outid,sizeof outid);
    HRESULT hr=p_GetDeviceID(in,&outid);
    out("deviceid %08lx %d\n",hr,memcmp(&before,&outid,sizeof outid)!=0);
}

/* dsbuf <slot> <bytes> <format> <flag>...: CreateSoundBuffer. */
static void op_dsbuf(void) {
    long s=num(1),bytes=num(2);
    WAVEFORMATEX w;
    if (bad || s<0 || s>=DS_SLOTS || bytes<0) { bad=1; return; }
    if (!dsdev) { out("nodev\n"); return; }
    int havefmt=ds_wave_format(ntok>3?tok[3]:"",&w);
    if (bad) return;
    DWORD flags=0;
    int ok=1;
    for (int i=4;i<ntok;i++) flags|=dsflags_token(tok[i],&ok);
    if (!ok) { bad=1; return; }
    free_buf((int)s);
    DSBUFFERDESC d;
    memset(&d,0,sizeof d);
    d.dwSize=sizeof d; d.dwFlags=flags; d.dwBufferBytes=(DWORD)bytes; d.lpwfxFormat=havefmt?&w:NULL;
    IDirectSoundBuffer *b=NULL;
    HRESULT hr=ds8?IDirectSound8_CreateSoundBuffer(dsdev8,&d,&b,NULL):IDirectSound_CreateSoundBuffer(dsdev,&d,&b,NULL);
    out("dsbuf %ld %08lx\n",s,hr);
    if (SUCCEEDED(hr)) {
        bufs[s].b=b;
        IDirectSoundBuffer_QueryInterface(b,&KZ_IID_IDirectSoundBuffer8,(void **)&bufs[s].b8);
    }
}
static void op_dsbcaps(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    DSBCAPS c;
    memset(&c,0xcc,sizeof c); c.dwSize=sizeof c;
    HRESULT hr=IDirectSoundBuffer_GetCaps(b->b,&c);
    out("bcaps %08lx %08lx %lu\n",hr,c.dwFlags,c.dwBufferBytes);
}
static void op_dsbfmt(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    WAVEFORMATEX w;
    memset(&w,0xcc,sizeof w);
    DWORD n=0xcccccccc;
    HRESULT hr=IDirectSoundBuffer_GetFormat(b->b,&w,sizeof w,&n);
    out("bfmt %08lx %lu ",hr,n); print_wave(&w); out("\n");
}
static void op_dsbsetfmt(void) {
    DsBuf *b=ds_slot(1);
    WAVEFORMATEX w;
    int havefmt=ntok>2?ds_wave_format(tok[2],&w):0;
    if (gone()) return;
    HRESULT hr=IDirectSoundBuffer_SetFormat(b->b,havefmt?&w:NULL);
    out("bsetfmt %08lx\n",hr);
}
static void op_dsbget(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    if (is(2,"freq")) { DWORD v=0xcccccccc; HRESULT hr=IDirectSoundBuffer_GetFrequency(b->b,&v); out("bget freq %08lx %lu\n",hr,v); }
    else if (is(2,"pan")) { LONG v=0x5555; HRESULT hr=IDirectSoundBuffer_GetPan(b->b,&v); out("bget pan %08lx %ld\n",hr,v); }
    else if (is(2,"vol")) { LONG v=0x5555; HRESULT hr=IDirectSoundBuffer_GetVolume(b->b,&v); out("bget vol %08lx %ld\n",hr,v); }
    else if (is(2,"status")) { DWORD v=0xcccccccc; HRESULT hr=IDirectSoundBuffer_GetStatus(b->b,&v); out("bget status %08lx %08lx\n",hr,v); }
    else if (is(2,"pos")) { DWORD p=0xcccccccc,w=0xcccccccc; HRESULT hr=IDirectSoundBuffer_GetCurrentPosition(b->b,&p,&w); out("bget pos %08lx %lu %lu\n",hr,p,w); }
    else bad=1;
}
static void op_dsbset(void) {
    DsBuf *b=ds_slot(1);
    long v=num(3);
    if (gone()) return;
    HRESULT hr;
    if (is(2,"freq")) hr=IDirectSoundBuffer_SetFrequency(b->b,(DWORD)v);
    else if (is(2,"pan")) hr=IDirectSoundBuffer_SetPan(b->b,v);
    else if (is(2,"vol")) hr=IDirectSoundBuffer_SetVolume(b->b,v);
    else if (is(2,"pos")) hr=IDirectSoundBuffer_SetCurrentPosition(b->b,(DWORD)v);
    else { bad=1; return; }
    out("bset %s %08lx\n",tok[2],hr);
}
static void op_dsbplay(void) {
    DsBuf *b=ds_slot(1);
    long flags=num(2);
    if (gone()) return;
    HRESULT hr=IDirectSoundBuffer_Play(b->b,0,0,(DWORD)flags);
    out("bplay %08lx\n",hr);
}
static void op_dsbstop(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    HRESULT hr=IDirectSoundBuffer_Stop(b->b);
    out("bstop %08lx\n",hr);
}
static void op_dsbrestore(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    HRESULT hr=IDirectSoundBuffer_Restore(b->b);
    out("brestore %08lx\n",hr);
}
static void op_dsbinit(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    WAVEFORMATEX w;
    ds_wave_format("pcm16s44",&w);
    DSBUFFERDESC d;
    memset(&d,0,sizeof d); d.dwSize=sizeof d; d.dwBufferBytes=4096; d.lpwfxFormat=&w;
    HRESULT hr=IDirectSoundBuffer_Initialize(b->b,dsdev,&d);
    out("binit %08lx\n",hr);
}
static void op_dsblock(void) {
    DsBuf *b=ds_slot(1);
    long off=num(2),bytes=num(3),flags=num(4);
    if (bad || off<0 || bytes<0) { bad=1; return; }
    if (gone()) return;
    void *p1=NULL,*p2=NULL;
    DWORD n1=0xcccccccc,n2=0xcccccccc;
    HRESULT hr=IDirectSoundBuffer_Lock(b->b,(DWORD)off,(DWORD)bytes,&p1,&n1,&p2,&n2,(DWORD)flags);
    out("block %08lx %lu %lu ",hr,n1,n2);
    if (SUCCEEDED(hr)) {
        print_bytes_prefix(p1,n1); out(" "); print_bytes_prefix(p2,n2);
        b->lock1=p1; b->lock2=p2; b->lockn1=n1; b->lockn2=n2; b->locked=1;
    }
    out("\n");
}
static void op_dsbwrite(void) {
    DsBuf *b=ds_slot(1);
    unsigned x=(unsigned)num(2);
    if (gone()) return;
    if (!x) x=0x9e3779b9;
    if (!b->locked) { out("nolock\n"); return; }
    for (DWORD k=0;k<b->lockn1;k++) { x^=x<<13; x^=x>>17; x^=x<<5; ((unsigned char *)b->lock1)[k]=(unsigned char)x; }
    for (DWORD k=0;k<b->lockn2;k++) { x^=x<<13; x^=x>>17; x^=x<<5; ((unsigned char *)b->lock2)[k]=(unsigned char)x; }
    out("bwrite\n");
}
static void op_dsbunlock(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    HRESULT hr=IDirectSoundBuffer_Unlock(b->b,b->lock1,b->lockn1,b->lock2,b->lockn2);
    out("bunlock %08lx\n",hr);
    b->locked=0; b->lock1=b->lock2=NULL; b->lockn1=b->lockn2=0;
}
static void op_dsbdup(void) {
    long d=num(1);
    DsBuf *s=ds_slot(2);
    if (bad || d<0 || d>=DS_SLOTS) { bad=1; return; }
    if (!dsdev) { out("nodev\n"); return; }
    if (gone()) return;
    free_buf((int)d);
    IDirectSoundBuffer *nb=NULL;
    HRESULT hr=ds8?IDirectSound8_DuplicateSoundBuffer(dsdev8,s->b,&nb):IDirectSound_DuplicateSoundBuffer(dsdev,s->b,&nb);
    out("bdup %ld %08lx\n",d,hr);
    if (SUCCEEDED(hr)) {
        bufs[d].b=nb;
        IDirectSoundBuffer_QueryInterface(nb,&KZ_IID_IDirectSoundBuffer8,(void **)&bufs[d].b8);
    }
}
static void op_dsbnotify(void) {
    DsBuf *b=ds_slot(1);
    long n=num(2);
    if (bad || n<0 || n>16 || ntok!=3+n) { bad=1; return; }
    if (gone()) return;
    IDirectSoundNotify *notify=NULL;
    HRESULT qh=IDirectSoundBuffer_QueryInterface(b->b,&KZ_IID_IDirectSoundNotify,(void **)&notify);
    if (FAILED(qh)) { out("bnotify qi %08lx\n",qh); return; }
    DSBPOSITIONNOTIFY pos[16];
    HANDLE ev[16];
    for (int k=0;k<n;k++) {
        pos[k].dwOffset=(DWORD)num(3+k);
        ev[k]=CreateEventA(NULL,FALSE,FALSE,NULL);
        pos[k].hEventNotify=ev[k];
    }
    if (bad) { for (int k=0;k<n;k++) CloseHandle(ev[k]); IDirectSoundNotify_Release(notify); return; }
    HRESULT hr=IDirectSoundNotify_SetNotificationPositions(notify,(DWORD)n,pos);
    out("bnotify %08lx\n",hr);
    for (int k=0;k<n;k++) CloseHandle(ev[k]);
    IDirectSoundNotify_Release(notify);
}
typedef struct { const char *name; const GUID *cls,*iid; int size; } FxDef;
#define FXDEF(n,c,i,t) { n, c, i, sizeof(t) }
static const FxDef fxdefs[]={
    FXDEF("gargle",&KZ_DSFX_GARGLE,&KZ_FXIID_GARGLE,DSFXGargle),
    FXDEF("chorus",&KZ_DSFX_CHORUS,&KZ_FXIID_CHORUS,DSFXChorus),
    FXDEF("flanger",&KZ_DSFX_FLANGER,&KZ_FXIID_FLANGER,DSFXFlanger),
    FXDEF("echo",&KZ_DSFX_ECHO,&KZ_FXIID_ECHO,DSFXEcho),
    FXDEF("distortion",&KZ_DSFX_DISTORTION,&KZ_FXIID_DISTORTION,DSFXDistortion),
    FXDEF("compressor",&KZ_DSFX_COMPRESSOR,&KZ_FXIID_COMPRESSOR,DSFXCompressor),
    FXDEF("parameq",&KZ_DSFX_PARAMEQ,&KZ_FXIID_PARAMEQ,DSFXParamEq),
    FXDEF("i3dl2",&KZ_DSFX_I3DL2REVERB,&KZ_FXIID_I3DL2REVERB,DSFXI3DL2Reverb),
    FXDEF("waves",&KZ_DSFX_WAVESREVERB,&KZ_FXIID_WAVESREVERB,DSFXWavesReverb),
};
static const FxDef *fxdef(int i) {
    if (i>=ntok) { bad=1; return NULL; }
    for (unsigned k=0;k<sizeof fxdefs/sizeof *fxdefs;k++) if (!strcmp(tok[i],fxdefs[k].name)) return &fxdefs[k];
    bad=1;
    return NULL;
}
static DsBuf *dsb8_slot(int i) {
    DsBuf *b=ds_slot(i);
    if (gone()) return NULL;
    if (!b->b8) skip("nobuf8");
    return b;
}
static void op_dsbfx(void) {
    DsBuf *b=dsb8_slot(1);
    if (gone()) return;
    int n=ntok-2;
    DSEFFECTDESC fx[8];
    DWORD result[8];
    if (n<0 || n>8) { bad=1; return; }
    memset(fx,0,sizeof fx);
    for (int k=0;k<n;k++) {
        const FxDef *d=fxdef(2+k);
        if (!d) return;
        fx[k].dwSize=sizeof fx[k];
        fx[k].dwFlags=DSFX_LOCSOFTWARE;
        fx[k].guidDSFXClass=*d->cls;
        result[k]=0xcccccccc;
    }
    HRESULT hr=IDirectSoundBuffer8_SetFX(b->b8,n,n?fx:NULL,result);
    out("bfx %08lx",hr);
    for (int k=0;k<n;k++) out(" %lu",result[k]);
    out("\n");
}
static void op_dsbacquire(void) {
    DsBuf *b=dsb8_slot(1);
    long flags=num(2),n=num(3);
    if (bad || n<0 || n>8) { bad=1; return; }
    if (gone()) return;
    DWORD result[8];
    for (int k=0;k<8;k++) result[k]=0xcccccccc;
    HRESULT hr=IDirectSoundBuffer8_AcquireResources(b->b8,(DWORD)flags,(DWORD)n,result);
    out("bacquire %08lx",hr);
    for (int k=0;k<n;k++) out(" %lu",result[k]);
    out("\n");
}
static HRESULT fx_object(DsBuf *b,const FxDef *d,DWORD index,void **obj) {
    *obj=NULL;
    if (!b || !b->b8) return E_INVALIDARG;
    return IDirectSoundBuffer8_GetObjectInPath(b->b8,d->cls,index,d->iid,(void **)obj);
}
static void com_release(void *obj) {
    ((IUnknown *)obj)->lpVtbl->Release((IUnknown *)obj);
}
static HRESULT fx_get_params(const FxDef *d,void *obj,void *params) {
    if (d==&fxdefs[0]) return IDirectSoundFXGargle_GetAllParameters((IDirectSoundFXGargle *)obj,(DSFXGargle *)params);
    if (d==&fxdefs[1]) return IDirectSoundFXChorus_GetAllParameters((IDirectSoundFXChorus *)obj,(DSFXChorus *)params);
    if (d==&fxdefs[2]) return IDirectSoundFXFlanger_GetAllParameters((IDirectSoundFXFlanger *)obj,(DSFXFlanger *)params);
    if (d==&fxdefs[3]) return IDirectSoundFXEcho_GetAllParameters((IDirectSoundFXEcho *)obj,(DSFXEcho *)params);
    if (d==&fxdefs[4]) return IDirectSoundFXDistortion_GetAllParameters((IDirectSoundFXDistortion *)obj,(DSFXDistortion *)params);
    if (d==&fxdefs[5]) return IDirectSoundFXCompressor_GetAllParameters((IDirectSoundFXCompressor *)obj,(DSFXCompressor *)params);
    if (d==&fxdefs[6]) return IDirectSoundFXParamEq_GetAllParameters((IDirectSoundFXParamEq *)obj,(DSFXParamEq *)params);
    if (d==&fxdefs[7]) return IDirectSoundFXI3DL2Reverb_GetAllParameters((IDirectSoundFXI3DL2Reverb *)obj,(DSFXI3DL2Reverb *)params);
    return IDirectSoundFXWavesReverb_GetAllParameters((IDirectSoundFXWavesReverb *)obj,(DSFXWavesReverb *)params);
}
static HRESULT fx_set_params(const FxDef *d,void *obj,const void *params) {
    if (d==&fxdefs[0]) return IDirectSoundFXGargle_SetAllParameters((IDirectSoundFXGargle *)obj,(const DSFXGargle *)params);
    if (d==&fxdefs[1]) return IDirectSoundFXChorus_SetAllParameters((IDirectSoundFXChorus *)obj,(const DSFXChorus *)params);
    if (d==&fxdefs[2]) return IDirectSoundFXFlanger_SetAllParameters((IDirectSoundFXFlanger *)obj,(const DSFXFlanger *)params);
    if (d==&fxdefs[3]) return IDirectSoundFXEcho_SetAllParameters((IDirectSoundFXEcho *)obj,(const DSFXEcho *)params);
    if (d==&fxdefs[4]) return IDirectSoundFXDistortion_SetAllParameters((IDirectSoundFXDistortion *)obj,(const DSFXDistortion *)params);
    if (d==&fxdefs[5]) return IDirectSoundFXCompressor_SetAllParameters((IDirectSoundFXCompressor *)obj,(const DSFXCompressor *)params);
    if (d==&fxdefs[6]) return IDirectSoundFXParamEq_SetAllParameters((IDirectSoundFXParamEq *)obj,(const DSFXParamEq *)params);
    if (d==&fxdefs[7]) return IDirectSoundFXI3DL2Reverb_SetAllParameters((IDirectSoundFXI3DL2Reverb *)obj,(const DSFXI3DL2Reverb *)params);
    return IDirectSoundFXWavesReverb_SetAllParameters((IDirectSoundFXWavesReverb *)obj,(const DSFXWavesReverb *)params);
}
static void op_dsbfxobj(void) {
    DsBuf *b=dsb8_slot(1);
    long index=num(2);
    const FxDef *d=fxdef(3);
    if (bad || !d) { bad=1; return; }
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,d,(DWORD)index,&obj);
    out("bfxobj %08lx\n",hr);
    if (obj) com_release(obj);
}
static void op_dsbfxget(void) {
    DsBuf *b=dsb8_slot(1);
    const FxDef *d=fxdef(2);
    if (!d) return;
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,d,0,&obj);
    if (FAILED(hr)) { out("bfxget obj %08lx\n",hr); return; }
    unsigned char params[64];
    memset(params,0xcc,sizeof params);
    hr=fx_get_params(d,obj,params);
    out("bfxget %08lx",hr);
    print_words(params,d->size);
    out("\n");
    com_release(obj);
}
static int hexval(char c) { return c>='0'&&c<='9'?c-'0':c>='a'&&c<='f'?c-'a'+10:-1; }
static int hexbytes(int i,unsigned char *b,int max) {
    if (i>=ntok) { bad=1; return -1; }
    int n=(int)strlen(tok[i]);
    if (n%2 || n/2>max) { bad=1; return -1; }
    for (int k=0;k<n/2;k++) {
        int h=hexval(tok[i][2*k]),l=hexval(tok[i][2*k+1]);
        if (h<0 || l<0) { bad=1; return -1; }
        b[k]=(unsigned char)(h<<4|l);
    }
    return n/2;
}
static void op_dsbfxset(void) {
    DsBuf *b=dsb8_slot(1);
    const FxDef *d=fxdef(2);
    unsigned char params[64];
    if (!d) return;
    int n=hexbytes(3,params,sizeof params);
    if (bad) return;
    if (n!=d->size) { bad=1; return; }
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,d,0,&obj);
    if (FAILED(hr)) { out("bfxset obj %08lx\n",hr); return; }
    hr=fx_set_params(d,obj,params);
    out("bfxset %08lx\n",hr);
    com_release(obj);
}
static void op_dsbfxpreset(void) {
    DsBuf *b=dsb8_slot(1);
    long v=num(2);
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,&fxdefs[7],0,&obj);
    if (FAILED(hr)) { out("bfxpreset obj %08lx\n",hr); return; }
    hr=IDirectSoundFXI3DL2Reverb_SetPreset((IDirectSoundFXI3DL2Reverb *)obj,(DWORD)v);
    out("bfxpreset %08lx\n",hr);
    com_release(obj);
}
static void op_dsbfxgetpreset(void) {
    DsBuf *b=dsb8_slot(1);
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,&fxdefs[7],0,&obj);
    if (FAILED(hr)) { out("bfxgetpreset obj %08lx\n",hr); return; }
    DWORD v=0xcccccccc;
    hr=IDirectSoundFXI3DL2Reverb_GetPreset((IDirectSoundFXI3DL2Reverb *)obj,&v);
    out("bfxgetpreset %08lx %lu\n",hr,v);
    com_release(obj);
}
static void op_dsbfxquality(void) {
    DsBuf *b=dsb8_slot(1);
    long v=num(2);
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,&fxdefs[7],0,&obj);
    if (FAILED(hr)) { out("bfxquality obj %08lx\n",hr); return; }
    hr=IDirectSoundFXI3DL2Reverb_SetQuality((IDirectSoundFXI3DL2Reverb *)obj,(LONG)v);
    out("bfxquality %08lx\n",hr);
    com_release(obj);
}
static void op_dsbfxgetquality(void) {
    DsBuf *b=dsb8_slot(1);
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=fx_object(b,&fxdefs[7],0,&obj);
    if (FAILED(hr)) { out("bfxgetquality obj %08lx\n",hr); return; }
    LONG v=0x5555;
    hr=IDirectSoundFXI3DL2Reverb_GetQuality((IDirectSoundFXI3DL2Reverb *)obj,&v);
    out("bfxgetquality %08lx %ld\n",hr,v);
    com_release(obj);
}

/* 3D listener/buffer state. */
static HRESULT get_listener(DsBuf *b,IDirectSound3DListener **l) {
    *l=NULL;
    return IDirectSoundBuffer_QueryInterface(b->b,&KZ_IID_IDirectSound3DListener,(void **)l);
}
static HRESULT get_3dbuf(DsBuf *b,IDirectSound3DBuffer **l) {
    *l=NULL;
    return IDirectSoundBuffer_QueryInterface(b->b,&KZ_IID_IDirectSound3DBuffer,(void **)l);
}
static void op_ds3l(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DListener *l=NULL;
    HRESULT hr=get_listener(b,&l);
    out("ds3l %08lx\n",hr);
    if (l) IDirectSound3DListener_Release(l);
}
static void op_ds3b(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DBuffer *l=NULL;
    HRESULT hr=get_3dbuf(b,&l);
    out("ds3b %08lx\n",hr);
    if (l) IDirectSound3DBuffer_Release(l);
}
static void op_ds3lget(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DListener *l=NULL;
    HRESULT qh=get_listener(b,&l);
    if (FAILED(qh)) { out("l3get obj %08lx\n",qh); return; }
    if (is(2,"all")) {
        DS3DLISTENER a;
        memset(&a,0,sizeof a); a.dwSize=sizeof a;
        HRESULT hr=IDirectSound3DListener_GetAllParameters(l,&a);
        out("l3get all %08lx",hr); print_words(&a,sizeof a); out("\n");
    } else if (is(2,"pos") || is(2,"vel")) {
        D3DVECTOR v={0,0,0};
        HRESULT hr=is(2,"pos")?IDirectSound3DListener_GetPosition(l,&v):IDirectSound3DListener_GetVelocity(l,&v);
        out("l3get %s %08lx",tok[2],hr); print_vec(&v); out("\n");
    } else if (is(2,"orient")) {
        D3DVECTOR f={0,0,0},t={0,0,0};
        HRESULT hr=IDirectSound3DListener_GetOrientation(l,&f,&t);
        out("l3get orient %08lx",hr); print_vec(&f); print_vec(&t); out("\n");
    } else if (is(2,"distance") || is(2,"doppler") || is(2,"rolloff")) {
        D3DVALUE v=0;
        HRESULT hr=is(2,"distance")?IDirectSound3DListener_GetDistanceFactor(l,&v):is(2,"doppler")?IDirectSound3DListener_GetDopplerFactor(l,&v):IDirectSound3DListener_GetRolloffFactor(l,&v);
        union { float f; unsigned u; } x; x.f=v;
        out("l3get %s %08lx %08x\n",tok[2],hr,x.u);
    } else bad=1;
    IDirectSound3DListener_Release(l);
}
static void op_ds3lset(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DListener *l=NULL;
    HRESULT qh=get_listener(b,&l);
    if (FAILED(qh)) { out("l3set obj %08lx\n",qh); return; }
    HRESULT hr=E_INVALIDARG;
    long apply=num(ntok-1);
    if (is(2,"pos") || is(2,"vel")) {
        float x=bits_float((unsigned long)num(3)),y=bits_float((unsigned long)num(4)),z=bits_float((unsigned long)num(5));
        hr=is(2,"pos")?IDirectSound3DListener_SetPosition(l,x,y,z,(DWORD)apply):IDirectSound3DListener_SetVelocity(l,x,y,z,(DWORD)apply);
    } else if (is(2,"orient")) {
        float x=bits_float((unsigned long)num(3)),y=bits_float((unsigned long)num(4)),z=bits_float((unsigned long)num(5));
        float tx=bits_float((unsigned long)num(6)),ty=bits_float((unsigned long)num(7)),tz=bits_float((unsigned long)num(8));
        hr=IDirectSound3DListener_SetOrientation(l,x,y,z,tx,ty,tz,(DWORD)apply);
    } else if (is(2,"distance") || is(2,"doppler") || is(2,"rolloff")) {
        float v=bits_float((unsigned long)num(3));
        hr=is(2,"distance")?IDirectSound3DListener_SetDistanceFactor(l,v,(DWORD)apply):is(2,"doppler")?IDirectSound3DListener_SetDopplerFactor(l,v,(DWORD)apply):IDirectSound3DListener_SetRolloffFactor(l,v,(DWORD)apply);
    } else bad=1;
    if (!bad) out("l3set %s %08lx\n",tok[2],hr);
    IDirectSound3DListener_Release(l);
}
static void op_ds3lall(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    if (ntok!=18) { bad=1; return; }
    IDirectSound3DListener *l=NULL;
    HRESULT qh=get_listener(b,&l);
    if (FAILED(qh)) { out("l3all obj %08lx\n",qh); return; }
    DS3DLISTENER a;
    memset(&a,0,sizeof a); a.dwSize=sizeof a;
    unsigned *u=(unsigned *)&a;
    for (int k=1;k<16;k++) u[k]=(unsigned)num(1+k);
    HRESULT hr=IDirectSound3DListener_SetAllParameters(l,&a,(DWORD)num(17));
    out("l3all %08lx\n",hr);
    IDirectSound3DListener_Release(l);
}
static void op_ds3lcommit(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DListener *l=NULL;
    HRESULT qh=get_listener(b,&l);
    if (FAILED(qh)) { out("l3commit obj %08lx\n",qh); return; }
    HRESULT hr=IDirectSound3DListener_CommitDeferredSettings(l);
    out("l3commit %08lx\n",hr);
    IDirectSound3DListener_Release(l);
}
static void op_ds3bget(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DBuffer *l=NULL;
    HRESULT qh=get_3dbuf(b,&l);
    if (FAILED(qh)) { out("b3get obj %08lx\n",qh); return; }
    if (is(2,"all")) {
        DS3DBUFFER a;
        memset(&a,0,sizeof a); a.dwSize=sizeof a;
        HRESULT hr=IDirectSound3DBuffer_GetAllParameters(l,&a);
        out("b3get all %08lx",hr); print_words(&a,sizeof a); out("\n");
    } else if (is(2,"pos") || is(2,"vel") || is(2,"coneorient")) {
        D3DVECTOR v={0,0,0};
        HRESULT hr=is(2,"pos")?IDirectSound3DBuffer_GetPosition(l,&v):is(2,"vel")?IDirectSound3DBuffer_GetVelocity(l,&v):IDirectSound3DBuffer_GetConeOrientation(l,&v);
        out("b3get %s %08lx",tok[2],hr); print_vec(&v); out("\n");
    } else if (is(2,"coneangles")) {
        DWORD in=0,outv=0;
        HRESULT hr=IDirectSound3DBuffer_GetConeAngles(l,&in,&outv);
        out("b3get coneangles %08lx %lu %lu\n",hr,in,outv);
    } else if (is(2,"conevol")) {
        LONG v=0; HRESULT hr=IDirectSound3DBuffer_GetConeOutsideVolume(l,&v);
        out("b3get conevol %08lx %ld\n",hr,v);
    } else if (is(2,"mode")) {
        DWORD v=0; HRESULT hr=IDirectSound3DBuffer_GetMode(l,&v);
        out("b3get mode %08lx %lu\n",hr,v);
    } else if (is(2,"maxdist") || is(2,"mindist")) {
        D3DVALUE v=0;
        HRESULT hr=is(2,"maxdist")?IDirectSound3DBuffer_GetMaxDistance(l,&v):IDirectSound3DBuffer_GetMinDistance(l,&v);
        union { float f; unsigned u; } x; x.f=v;
        out("b3get %s %08lx %08x\n",tok[2],hr,x.u);
    } else bad=1;
    IDirectSound3DBuffer_Release(l);
}
static void op_ds3bset(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    IDirectSound3DBuffer *l=NULL;
    HRESULT qh=get_3dbuf(b,&l);
    if (FAILED(qh)) { out("b3set obj %08lx\n",qh); return; }
    HRESULT hr=E_INVALIDARG;
    long apply=num(ntok-1);
    if (is(2,"pos") || is(2,"vel") || is(2,"coneorient")) {
        float x=bits_float((unsigned long)num(3)),y=bits_float((unsigned long)num(4)),z=bits_float((unsigned long)num(5));
        hr=is(2,"pos")?IDirectSound3DBuffer_SetPosition(l,x,y,z,(DWORD)apply):is(2,"vel")?IDirectSound3DBuffer_SetVelocity(l,x,y,z,(DWORD)apply):IDirectSound3DBuffer_SetConeOrientation(l,x,y,z,(DWORD)apply);
    } else if (is(2,"coneangles")) {
        DWORD in=(DWORD)num(3),outv=(DWORD)num(4);
        hr=IDirectSound3DBuffer_SetConeAngles(l,in,outv,(DWORD)apply);
    } else if (is(2,"conevol")) {
        hr=IDirectSound3DBuffer_SetConeOutsideVolume(l,(LONG)num(3),(DWORD)apply);
    } else if (is(2,"maxdist") || is(2,"mindist")) {
        float v=bits_float((unsigned long)num(3));
        hr=is(2,"maxdist")?IDirectSound3DBuffer_SetMaxDistance(l,v,(DWORD)apply):IDirectSound3DBuffer_SetMinDistance(l,v,(DWORD)apply);
    } else if (is(2,"mode")) {
        hr=IDirectSound3DBuffer_SetMode(l,(DWORD)num(3),(DWORD)apply);
    } else bad=1;
    if (!bad) out("b3set %s %08lx\n",tok[2],hr);
    IDirectSound3DBuffer_Release(l);
}
static void op_ds3ball(void) {
    DsBuf *b=ds_slot(1);
    if (gone()) return;
    if (ntok!=18) { bad=1; return; }
    IDirectSound3DBuffer *l=NULL;
    HRESULT qh=get_3dbuf(b,&l);
    if (FAILED(qh)) { out("b3all obj %08lx\n",qh); return; }
    DS3DBUFFER a;
    memset(&a,0,sizeof a); a.dwSize=sizeof a;
    unsigned *u=(unsigned *)&a;
    for (int k=1;k<16;k++) u[k]=(unsigned)num(1+k);
    HRESULT hr=IDirectSound3DBuffer_SetAllParameters(l,&a,(DWORD)num(17));
    out("b3all %08lx\n",hr);
    IDirectSound3DBuffer_Release(l);
}

/* capture */
static void op_dscap(void) {
    ds_load();
    for (int i=DS_CAP_SLOTS-1;i>=0;i--) free_capbuf(i);
    if (capdev) IDirectSoundCapture_Release(capdev);
    capdev=NULL; cap8=0;
    int eight=is(0,"dscap8");
    if (!dsmod || (eight && !p_DirectSoundCaptureCreate8) || (!eight && !p_DirectSoundCaptureCreate)) { out("cap none\n"); return; }
    HRESULT hr=eight?p_DirectSoundCaptureCreate8(NULL,&capdev,NULL):p_DirectSoundCaptureCreate(NULL,&capdev,NULL);
    cap8=eight && SUCCEEDED(hr);
    out("cap %08lx\n",hr);
    if (FAILED(hr)) { capdev=NULL; cap8=0; }
}
static void op_dscapcaps(void) {
    if (!capdev) { out("nodev\n"); return; }
    DSCCAPS c;
    memset(&c,0xcc,sizeof c); c.dwSize=sizeof c;
    HRESULT hr=IDirectSoundCapture_GetCaps(capdev,&c);
    out("capcaps %08lx\n",hr);
}
static void op_dscapinit(void) {
    if (!capdev) { out("nodev\n"); return; }
    HRESULT hr=IDirectSoundCapture_Initialize(capdev,NULL);
    out("capinit %08lx\n",hr);
}
static void op_capbuf(void) {
    long s=num(1),bytes=num(2);
    WAVEFORMATEX w;
    if (bad || s<0 || s>=DS_CAP_SLOTS || bytes<0) { bad=1; return; }
    if (!capdev) { out("nodev\n"); return; }
    int havefmt=ds_wave_format(ntok>3?tok[3]:"",&w);
    if (bad) return;
    DWORD flags=0,fxcount=0;
    DSCEFFECTDESC fx[2];
    memset(fx,0,sizeof fx);
    for (int i=4;i<ntok;i++) {
        if (is(i,"fx")) flags|=DSCBCAPS_CTRLFX;
        else if (is(i,"aec") || is(i,"ns")) {
            if (fxcount>=2) { bad=1; return; }
            fx[fxcount].dwSize=sizeof fx[fxcount];
            fx[fxcount].dwFlags=DSCFX_LOCSOFTWARE;
            fx[fxcount].guidDSCFXClass=is(i,"aec")?KZ_DSCFX_CLASS_AEC:KZ_DSCFX_CLASS_NS;
            fx[fxcount].guidDSCFXInstance=is(i,"aec")?KZ_DSCFX_MS_AEC:KZ_DSCFX_MS_NS;
            fxcount++;
        } else { bad=1; return; }
    }
    free_capbuf((int)s);
    DSCBUFFERDESC d;
    memset(&d,0,sizeof d);
    d.dwSize=sizeof d; d.dwFlags=flags; d.dwBufferBytes=(DWORD)bytes; d.lpwfxFormat=havefmt?&w:NULL;
    d.dwFXCount=fxcount; d.lpDSCFXDesc=fxcount?fx:NULL;
    IDirectSoundCaptureBuffer *b=NULL;
    HRESULT hr=IDirectSoundCapture_CreateCaptureBuffer(capdev,&d,&b,NULL);
    out("capbuf %ld %08lx\n",s,hr);
    if (SUCCEEDED(hr)) {
        capbufs[s].b=b;
        IDirectSoundCaptureBuffer_QueryInterface(b,&KZ_IID_IDirectSoundCaptureBuffer8,(void **)&capbufs[s].b8);
    }
}
static void op_capbcaps(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    DSCBCAPS c;
    memset(&c,0xcc,sizeof c); c.dwSize=sizeof c;
    HRESULT hr=IDirectSoundCaptureBuffer_GetCaps(b->b,&c);
    out("capbcaps %08lx %08lx %lu %lu\n",hr,c.dwFlags,c.dwBufferBytes,c.dwReserved);
}
static void op_capbfmt(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    WAVEFORMATEX w;
    memset(&w,0xcc,sizeof w);
    DWORD n=0xcccccccc;
    HRESULT hr=IDirectSoundCaptureBuffer_GetFormat(b->b,&w,sizeof w,&n);
    out("capbfmt %08lx %lu ",hr,n); print_wave(&w); out("\n");
}
static void op_capbget(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    if (is(2,"status")) {
        DWORD v=0xcccccccc;
        HRESULT hr=IDirectSoundCaptureBuffer_GetStatus(b->b,&v);
        out("capbget status %08lx %08lx\n",hr,v);
    } else if (is(2,"pos")) {
        DWORD c=0xcccccccc,r=0xcccccccc;
        HRESULT hr=IDirectSoundCaptureBuffer_GetCurrentPosition(b->b,&c,&r);
        out("capbget pos %08lx %lu %lu\n",hr,c,r);
    } else bad=1;
}
static void op_capbstart(void) {
    DsCapBuf *b=cap_slot(1);
    long flags=num(2);
    if (gone()) return;
    HRESULT hr=IDirectSoundCaptureBuffer_Start(b->b,(DWORD)flags);
    out("capbstart %08lx\n",hr);
}
static void op_capbstop(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    HRESULT hr=IDirectSoundCaptureBuffer_Stop(b->b);
    out("capbstop %08lx\n",hr);
}
static void op_capbinit(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    WAVEFORMATEX w;
    ds_wave_format("pcm16s44",&w);
    DSCBUFFERDESC d;
    memset(&d,0,sizeof d); d.dwSize=sizeof d; d.dwBufferBytes=4096; d.lpwfxFormat=&w;
    HRESULT hr=IDirectSoundCaptureBuffer_Initialize(b->b,capdev,&d);
    out("capbinit %08lx\n",hr);
}
static void op_capblock(void) {
    DsCapBuf *b=cap_slot(1);
    long off=num(2),bytes=num(3),flags=num(4);
    if (bad || off<0 || bytes<0) { bad=1; return; }
    if (gone()) return;
    void *p1=NULL,*p2=NULL;
    DWORD n1=0xcccccccc,n2=0xcccccccc;
    HRESULT hr=IDirectSoundCaptureBuffer_Lock(b->b,(DWORD)off,(DWORD)bytes,&p1,&n1,&p2,&n2,(DWORD)flags);
    out("capblock %08lx %lu %lu ",hr,n1,n2);
    if (SUCCEEDED(hr)) {
        print_bytes_prefix(p1,n1); out(" "); print_bytes_prefix(p2,n2);
        b->lock1=p1; b->lock2=p2; b->lockn1=n1; b->lockn2=n2; b->locked=1;
    }
    out("\n");
}
static void op_capbunlock(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    HRESULT hr=IDirectSoundCaptureBuffer_Unlock(b->b,b->lock1,b->lockn1,b->lock2,b->lockn2);
    out("capbunlock %08lx\n",hr);
    b->locked=0; b->lock1=b->lock2=NULL; b->lockn1=b->lockn2=0;
}
static void op_capbfxstatus(void) {
    DsCapBuf *b=cap_slot(1);
    long n=num(2);
    if (bad || n<0 || n>4) { bad=1; return; }
    if (gone()) return;
    if (!b->b8) { out("nocapbuf8\n"); return; }
    DWORD r[4];
    for (int k=0;k<4;k++) r[k]=0xcccccccc;
    HRESULT hr=capbuf8_fxstatus(b->b8,(DWORD)n,r);
    out("capbfxstatus %08lx",hr);
    for (int k=0;k<n;k++) out(" %08lx",r[k]);
    out("\n");
}
static void op_capbfxobj(void) {
    DsCapBuf *b=cap_slot(1);
    long idx=num(2);
    int aec=is(3,"aec");
    if (!aec && !is(3,"ns")) { bad=1; return; }
    if (gone()) return;
    if (!b->b8) { out("nocapbuf8\n"); return; }
    const GUID *cls=aec?&KZ_DSCFX_CLASS_AEC:&KZ_DSCFX_CLASS_NS;
    const GUID *iid=aec?&KZ_CFXIID_AEC:&KZ_CFXIID_NS;
    void *obj=NULL;
    HRESULT hr=IDirectSoundCaptureBuffer8_GetObjectInPath(b->b8,cls,(DWORD)idx,iid,(void **)&obj);
    out("capbfxobj %08lx\n",hr);
    if (obj) com_release(obj);
}


typedef struct KzAecVtbl {
    HRESULT (WINAPI *QueryInterface)(void *, REFIID, void **);
    ULONG (WINAPI *AddRef)(void *);
    ULONG (WINAPI *Release)(void *);
    HRESULT (WINAPI *SetAllParameters)(void *, const void *);
    HRESULT (WINAPI *GetAllParameters)(void *, void *);
    HRESULT (WINAPI *GetStatus)(void *, DWORD *);
    HRESULT (WINAPI *Reset)(void *);
} KzAecVtbl;
typedef struct KzAecObject { KzAecVtbl *lpVtbl; } KzAecObject;
typedef struct KzNsVtbl {
    HRESULT (WINAPI *QueryInterface)(void *, REFIID, void **);
    ULONG (WINAPI *AddRef)(void *);
    ULONG (WINAPI *Release)(void *);
    HRESULT (WINAPI *SetAllParameters)(void *, const void *);
    HRESULT (WINAPI *GetAllParameters)(void *, void *);
    HRESULT (WINAPI *Reset)(void *);
} KzNsVtbl;
typedef struct KzNsObject { KzNsVtbl *lpVtbl; } KzNsObject;
#define KzCaptureFXAec_GetAllParameters(p,a) ((KzAecObject *)(p))->lpVtbl->GetAllParameters((KzAecObject *)(p),(a))
#define KzCaptureFXAec_SetAllParameters(p,a) ((KzAecObject *)(p))->lpVtbl->SetAllParameters((KzAecObject *)(p),(a))
#define KzCaptureFXAec_GetStatus(p,a) ((KzAecObject *)(p))->lpVtbl->GetStatus((KzAecObject *)(p),(a))
#define KzCaptureFXAec_Reset(p) ((KzAecObject *)(p))->lpVtbl->Reset((KzAecObject *)(p))
#define KzCaptureFXNoiseSuppress_GetAllParameters(p,a) ((KzNsObject *)(p))->lpVtbl->GetAllParameters((KzNsObject *)(p),(a))
#define KzCaptureFXNoiseSuppress_SetAllParameters(p,a) ((KzNsObject *)(p))->lpVtbl->SetAllParameters((KzNsObject *)(p),(a))
#define KzCaptureFXNoiseSuppress_Reset(p) ((KzNsObject *)(p))->lpVtbl->Reset((KzNsObject *)(p))
static void capfx_release(int aec,void *obj) {
    if (aec) ((KzAecObject *)obj)->lpVtbl->Release((KzAecObject *)obj);
    else ((KzNsObject *)obj)->lpVtbl->Release((KzNsObject *)obj);
}
static HRESULT capfx_object(DsCapBuf *b,int aec,DWORD idx,void **obj) {
    const GUID *cls=aec?&KZ_DSCFX_CLASS_AEC:&KZ_DSCFX_CLASS_NS;
    const GUID *iid=aec?&KZ_CFXIID_AEC:&KZ_CFXIID_NS;
    *obj=NULL;
    if (!b || !b->b8) return E_INVALIDARG;
    return IDirectSoundCaptureBuffer8_GetObjectInPath(b->b8,cls,idx,iid,obj);
}
static void op_capbfxget(void) {
    DsCapBuf *b=cap_slot(1);
    int aec=is(2,"aec");
    if (!aec && !is(2,"ns")) { bad=1; return; }
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=capfx_object(b,aec,0,&obj);
    if (FAILED(hr)) { out("capbfxget obj %08lx\n",hr); return; }
    unsigned char params[16];
    memset(params,0xcc,sizeof params);
    int size=aec?12:4;
    if (aec) hr=KzCaptureFXAec_GetAllParameters(obj,params);
    else hr=KzCaptureFXNoiseSuppress_GetAllParameters(obj,params);
    out("capbfxget %08lx",hr);
    print_words(params,size);
    out("\n");
    capfx_release(aec,obj);
}
static void op_capbfxset(void) {
    DsCapBuf *b=cap_slot(1);
    int aec=is(2,"aec");
    unsigned char params[16];
    if (!aec && !is(2,"ns")) { bad=1; return; }
    int n=hexbytes(3,params,sizeof params);
    if (bad) return;
    if (n!=(aec?12:4)) { bad=1; return; }
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=capfx_object(b,aec,0,&obj);
    if (FAILED(hr)) { out("capbfxset obj %08lx\n",hr); return; }
    if (aec) hr=KzCaptureFXAec_SetAllParameters(obj,params);
    else hr=KzCaptureFXNoiseSuppress_SetAllParameters(obj,params);
    out("capbfxset %08lx\n",hr);
    capfx_release(aec,obj);
}
static void op_capbfxreset(void) {
    DsCapBuf *b=cap_slot(1);
    int aec=is(2,"aec");
    if (!aec && !is(2,"ns")) { bad=1; return; }
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=capfx_object(b,aec,0,&obj);
    if (FAILED(hr)) { out("capbfxreset obj %08lx\n",hr); return; }
    if (aec) hr=KzCaptureFXAec_Reset(obj);
    else hr=KzCaptureFXNoiseSuppress_Reset(obj);
    out("capbfxreset %08lx\n",hr);
    capfx_release(aec,obj);
}
static void op_capbfxaecstatus(void) {
    DsCapBuf *b=cap_slot(1);
    if (gone()) return;
    void *obj=NULL;
    HRESULT hr=capfx_object(b,1,0,&obj);
    if (FAILED(hr)) { out("capbfxaecstatus obj %08lx\n",hr); return; }
    DWORD v=0xcccccccc;
    hr=KzCaptureFXAec_GetStatus(obj,&v);
    out("capbfxaecstatus %08lx %08lx\n",hr,v);
    capfx_release(1,obj);
}

/* full duplex creation, followed by a deliberate Initialize call on the returned object */
static void op_dsfd(void) {
    ds_load();
    if (!dsmod || !p_DirectSoundFullDuplexCreate) { out("fd none\n"); return; }
    if (!dswindow) dswindow=kz_window();
    WAVEFORMATEX w;
    ds_wave_format("pcm16s44",&w);
    DSCBUFFERDESC cd;
    memset(&cd,0,sizeof cd); cd.dwSize=sizeof cd; cd.dwBufferBytes=4096; cd.lpwfxFormat=&w;
    DSBUFFERDESC bd;
    memset(&bd,0,sizeof bd); bd.dwSize=sizeof bd; bd.dwBufferBytes=4096; bd.lpwfxFormat=&w;
    IDirectSoundFullDuplex *fd=NULL;
    IDirectSoundCaptureBuffer8 *cb=NULL;
    IDirectSoundBuffer8 *pb=NULL;
    HRESULT hr=p_DirectSoundFullDuplexCreate(NULL,NULL,&cd,&bd,dswindow,DSSCL_NORMAL,&fd,&cb,&pb,NULL);
    out("fd %08lx %d %d %d\n",hr,fd!=NULL,cb!=NULL,pb!=NULL);
    if (fd) {
        IDirectSoundCaptureBuffer8 *cb2=NULL;
        IDirectSoundBuffer8 *pb2=NULL;
        HRESULT ih=IDirectSoundFullDuplex_Initialize(fd,NULL,NULL,&cd,&bd,dswindow,DSSCL_NORMAL,&cb2,&pb2);
        out("fdinit %08lx %d %d\n",ih,cb2!=NULL,pb2!=NULL);
        IDirectSoundFullDuplex_Release(fd);
    }
    if (cb) IDirectSoundCaptureBuffer8_Release(cb);
    if (pb) IDirectSoundBuffer8_Release(pb);
}

static const struct kz_op ops[]={
    {"ds",op_ds},{"ds8",op_ds},{"dscoop",op_dscoop},{"dscaps",op_dscaps},{"dscompact",op_dscompact},
    {"dsspeaker",op_dsspeaker},{"dsspeakerset",op_dsspeakerset},{"dsinit",op_dsinit},{"dsverify",op_dsverify},
    {"dsenum",op_dsenum},{"dsenumw",op_dsenum},{"dscenum",op_dscenum},{"dscenumw",op_dscenum},{"dsdeviceid",op_dsdeviceid},
    {"dsbuf",op_dsbuf},{"dsbcaps",op_dsbcaps},{"dsbfmt",op_dsbfmt},{"dsbsetfmt",op_dsbsetfmt},
    {"dsbget",op_dsbget},{"dsbset",op_dsbset},{"dsbplay",op_dsbplay},{"dsbstop",op_dsbstop},{"dsbrestore",op_dsbrestore},{"dsbinit",op_dsbinit},
    {"dsblock",op_dsblock},{"dsbwrite",op_dsbwrite},{"dsbunlock",op_dsbunlock},{"dsbdup",op_dsbdup},{"dsbnotify",op_dsbnotify},
    {"dsbfx",op_dsbfx},{"dsbacquire",op_dsbacquire},{"dsbfxobj",op_dsbfxobj},{"dsbfxget",op_dsbfxget},{"dsbfxset",op_dsbfxset},
    {"dsbfxpreset",op_dsbfxpreset},{"dsbfxgetpreset",op_dsbfxgetpreset},{"dsbfxquality",op_dsbfxquality},{"dsbfxgetquality",op_dsbfxgetquality},
    {"ds3l",op_ds3l},{"ds3lget",op_ds3lget},{"ds3lset",op_ds3lset},{"ds3lall",op_ds3lall},{"ds3lcommit",op_ds3lcommit},
    {"ds3b",op_ds3b},{"ds3bget",op_ds3bget},{"ds3bset",op_ds3bset},{"ds3ball",op_ds3ball},
    {"dscap",op_dscap},{"dscap8",op_dscap},{"dscapcaps",op_dscapcaps},{"dscapinit",op_dscapinit},
    {"capbuf",op_capbuf},{"capbcaps",op_capbcaps},{"capbfmt",op_capbfmt},{"capbget",op_capbget},{"capbstart",op_capbstart},
    {"capbstop",op_capbstop},{"capbinit",op_capbinit},{"capblock",op_capblock},{"capbunlock",op_capbunlock},
    {"capbfxstatus",op_capbfxstatus},{"capbfxobj",op_capbfxobj},{"capbfxget",op_capbfxget},{"capbfxset",op_capbfxset},
    {"capbfxreset",op_capbfxreset},{"capbfxaecstatus",op_capbfxaecstatus},{"dsfd",op_dsfd},{0}
};
const struct kz_api dsound_api={"dsound",ops,dsound_reset};
