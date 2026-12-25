#include "core.h"
#include <objbase.h>
#include <mmreg.h>
#include <xaudio2.h>
#include <xapo.h>
#include <xapofx.h>
#include <xaudio2fx.h>

/* XAudio2 2.8 (xaudio2_8.dll, loaded when a case first asks for it), its XAPOs and
 * hrtfapo.dll. Every HRESULT is printed. Asynchronous callbacks are summarized as stable
 * booleans/counts after a deliberately oversized silence, never as processing-pass counts. */

#define XA_SLOTS 8
#define XA_FX_SLOTS 8

static const GUID KZ_IID_IXAPO = {0xa410b984,0x9839,0x4819,{0xa0,0xbe,0x28,0x56,0xae,0x6b,0x3a,0xdb}};
static const GUID KZ_IID_IXAPOParameters = {0x26d95c66,0x80f2,0x499a,{0xad,0x54,0x5a,0xe7,0xf0,0x1c,0x6d,0x98}};
static const GUID KZ_IID_IXAPOHrtfParameters = {0x15b3cd66,0xe9de,0x4464,{0xb6,0xe6,0x2b,0xc3,0xcf,0x63,0xd4,0x55}};
static const GUID KZ_IID_IXAudio2Extension = {0x84ac29bb,0xd619,0x44d2,{0xb1,0x97,0xe4,0xac,0xf7,0xdf,0x3e,0xd6}};
static const GUID KZ_IID_IXAudio2 = {0x2b02e3cf,0x2e0b,0x4ec3,{0xbe,0x45,0x1b,0x2a,0x3f,0xe7,0x21,0x0d}};
static const GUID KZ_PCM_SUBTYPE = {0x00000001,0x0000,0x0010,{0x80,0x00,0x00,0xaa,0x00,0x38,0x9b,0x71}};
static const GUID KZ_FLOAT_SUBTYPE = {0x00000003,0x0000,0x0010,{0x80,0x00,0x00,0xaa,0x00,0x38,0x9b,0x71}};
static const GUID KZ_CLSID_AudioVolumeMeter = {0x4fc3b166,0x972a,0x40cf,{0xbc,0x37,0x7d,0xb0,0x3d,0xb2,0xfb,0xa3}};
static const GUID KZ_CLSID_AudioReverb = {0xc2633b16,0x471b,0x4498,{0xb8,0xc5,0x4f,0x09,0x59,0xe2,0xec,0x09}};
static const GUID KZ_CLSID_FXEQ = {0xf5e01117,0xd6c4,0x485a,{0xa3,0xf5,0x69,0x51,0x96,0xf3,0xdb,0xfa}};
static const GUID KZ_CLSID_FXMasteringLimiter = {0xc4137916,0x2be1,0x46fd,{0x85,0x99,0x44,0x15,0x36,0xf4,0x98,0x56}};
static const GUID KZ_CLSID_FXReverb = {0x7d9aca56,0xcb68,0x4807,{0xb6,0x32,0xb1,0x37,0x35,0x2e,0x85,0x96}};
static const GUID KZ_CLSID_FXEcho = {0x5039d740,0xf736,0x449a,{0x84,0xd3,0xa5,0x62,0x02,0x55,0x7b,0x87}};

typedef struct HrtfPosition { float x,y,z; } HrtfPosition;
typedef struct HrtfOrientation { float element[9]; } HrtfOrientation;
typedef struct HrtfDirectivity { int type; float scaling; } HrtfDirectivity;
typedef struct HrtfDistanceDecay { int type; float maxGain,minGain,unityGainDistance,cutoffDistance; } HrtfDistanceDecay;
typedef struct HrtfApoInit { HrtfDistanceDecay *distanceDecay; HrtfDirectivity *directivity; } HrtfApoInit;
typedef struct IXAPOHrtfParameters IXAPOHrtfParameters;
typedef struct IXAPOHrtfParametersVtbl {
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(IXAPOHrtfParameters *,REFIID,void **);
    ULONG (STDMETHODCALLTYPE *AddRef)(IXAPOHrtfParameters *);
    ULONG (STDMETHODCALLTYPE *Release)(IXAPOHrtfParameters *);
    HRESULT (STDMETHODCALLTYPE *SetSourcePosition)(IXAPOHrtfParameters *,const HrtfPosition *);
    HRESULT (STDMETHODCALLTYPE *SetSourceOrientation)(IXAPOHrtfParameters *,const HrtfOrientation *);
    HRESULT (STDMETHODCALLTYPE *SetSourceGain)(IXAPOHrtfParameters *,float);
    HRESULT (STDMETHODCALLTYPE *SetEnvironment)(IXAPOHrtfParameters *,int);
} IXAPOHrtfParametersVtbl;
struct IXAPOHrtfParameters { const IXAPOHrtfParametersVtbl *lpVtbl; };

typedef struct KzXapoLock {
    const WAVEFORMATEX *pFormat;
    UINT32 MaxFrameCount;
} KzXapoLock;
typedef struct KzXapo KzXapo;
typedef struct KzXapoVtbl {
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(KzXapo *,REFIID,void **);
    ULONG (STDMETHODCALLTYPE *AddRef)(KzXapo *);
    ULONG (STDMETHODCALLTYPE *Release)(KzXapo *);
    HRESULT (STDMETHODCALLTYPE *GetRegistrationProperties)(KzXapo *,XAPO_REGISTRATION_PROPERTIES **);
    HRESULT (STDMETHODCALLTYPE *IsInputFormatSupported)(KzXapo *,const WAVEFORMATEX *,const WAVEFORMATEX *,WAVEFORMATEX **);
    HRESULT (STDMETHODCALLTYPE *IsOutputFormatSupported)(KzXapo *,const WAVEFORMATEX *,const WAVEFORMATEX *,WAVEFORMATEX **);
    HRESULT (STDMETHODCALLTYPE *Initialize)(KzXapo *,const void *,UINT32);
    void (STDMETHODCALLTYPE *Reset)(KzXapo *);
    HRESULT (STDMETHODCALLTYPE *LockForProcess)(KzXapo *,UINT32,const KzXapoLock *,UINT32,const KzXapoLock *);
    void (STDMETHODCALLTYPE *UnlockForProcess)(KzXapo *);
    void (STDMETHODCALLTYPE *Process)(KzXapo *,UINT32,const XAPO_PROCESS_BUFFER_PARAMETERS *,UINT32,XAPO_PROCESS_BUFFER_PARAMETERS *,BOOL);
    UINT32 (STDMETHODCALLTYPE *CalcInputFrames)(KzXapo *,UINT32);
    UINT32 (STDMETHODCALLTYPE *CalcOutputFrames)(KzXapo *,UINT32);
} KzXapoVtbl;
struct KzXapo { const KzXapoVtbl *lpVtbl; };
typedef struct KzXapoParameters KzXapoParameters;
typedef struct KzXapoParametersVtbl {
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(KzXapoParameters *,REFIID,void **);
    ULONG (STDMETHODCALLTYPE *AddRef)(KzXapoParameters *);
    ULONG (STDMETHODCALLTYPE *Release)(KzXapoParameters *);
    void (STDMETHODCALLTYPE *SetParameters)(KzXapoParameters *,const void *,UINT32);
    void (STDMETHODCALLTYPE *GetParameters)(KzXapoParameters *,void *,UINT32);
} KzXapoParametersVtbl;
struct KzXapoParameters { const KzXapoParametersVtbl *lpVtbl; };
#define KzXapo_Release(T) ((KzXapo *)(T))->lpVtbl->Release((KzXapo *)(T))
#define KzXapo_GetRegistrationProperties(T,a) ((KzXapo *)(T))->lpVtbl->GetRegistrationProperties((KzXapo *)(T),(a))
#define KzXapo_IsInputFormatSupported(T,a,b,c) ((KzXapo *)(T))->lpVtbl->IsInputFormatSupported((KzXapo *)(T),(a),(b),(c))
#define KzXapo_IsOutputFormatSupported(T,a,b,c) ((KzXapo *)(T))->lpVtbl->IsOutputFormatSupported((KzXapo *)(T),(a),(b),(c))
#define KzXapo_Initialize(T,a,b) ((KzXapo *)(T))->lpVtbl->Initialize((KzXapo *)(T),(a),(b))
#define KzXapo_Reset(T) ((KzXapo *)(T))->lpVtbl->Reset((KzXapo *)(T))
#define KzXapo_LockForProcess(T,a,b,c,d) ((KzXapo *)(T))->lpVtbl->LockForProcess((KzXapo *)(T),(a),(b),(c),(d))
#define KzXapo_UnlockForProcess(T) ((KzXapo *)(T))->lpVtbl->UnlockForProcess((KzXapo *)(T))
#define KzXapo_Process(T,a,b,c,d,e) ((KzXapo *)(T))->lpVtbl->Process((KzXapo *)(T),(a),(b),(c),(d),(e))
#define KzXapo_CalcInputFrames(T,a) ((KzXapo *)(T))->lpVtbl->CalcInputFrames((KzXapo *)(T),(a))
#define KzXapo_CalcOutputFrames(T,a) ((KzXapo *)(T))->lpVtbl->CalcOutputFrames((KzXapo *)(T),(a))
#define KzXapoParameters_Release(T) ((KzXapoParameters *)(T))->lpVtbl->Release((KzXapoParameters *)(T))
#define KzXapoParameters_SetParameters(T,a,b) ((KzXapoParameters *)(T))->lpVtbl->SetParameters((KzXapoParameters *)(T),(a),(b))
#define KzXapoParameters_GetParameters(T,a,b) ((KzXapoParameters *)(T))->lpVtbl->GetParameters((KzXapoParameters *)(T),(a),(b))

typedef struct KzXaExtension KzXaExtension;
typedef struct KzXaExtensionVtbl {
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(KzXaExtension *,REFIID,void **);
    ULONG (STDMETHODCALLTYPE *AddRef)(KzXaExtension *);
    ULONG (STDMETHODCALLTYPE *Release)(KzXaExtension *);
    void (STDMETHODCALLTYPE *GetProcessingQuantum)(KzXaExtension *,UINT32 *,UINT32 *);
    void (STDMETHODCALLTYPE *GetProcessor)(KzXaExtension *,XAUDIO2_PROCESSOR *);
} KzXaExtensionVtbl;
struct KzXaExtension { const KzXaExtensionVtbl *lpVtbl; };

typedef HRESULT (WINAPI *XACreateVer)(IXAudio2 **,UINT32,XAUDIO2_PROCESSOR,DWORD);
typedef HRESULT (WINAPI *XACreateKind)(IUnknown **);
typedef HRESULT (CDECL *XACreateFx)(REFCLSID,IUnknown **,void *,UINT32);
typedef HRESULT (WINAPI *XACreateHrtf)(const HrtfApoInit *,IXAPO **);

static HMODULE xamod, hrtfmod;
static XACreateVer p_createver;
static XACreateKind p_createmeter, p_createreverb;
static XACreateFx p_createfx;
static XACreateHrtf p_createhrtf;
static int comtried;

static IXAudio2 *xa;
static IXAudio2MasteringVoice *master;
static void *voices[XA_SLOTS];
static int voicekind[XA_SLOTS]; /* 1 source, 2 submix */
static IUnknown *fx[XA_FX_SLOTS];
#ifdef _MSC_VER
__declspec(align(16)) static BYTE audio_mem[8192];
#else
static BYTE audio_mem[8192] __attribute__((aligned(16)));
#endif

static void xa_load(void) {
    if (!xamod) {
        xamod = LoadLibraryA("xaudio2_8.dll");
        if (xamod) {
            p_createver = (XACreateVer)GetProcAddress(xamod,"XAudio2CreateWithVersionInfo");
            p_createmeter = (XACreateKind)GetProcAddress(xamod,"CreateAudioVolumeMeter");
            p_createreverb = (XACreateKind)GetProcAddress(xamod,"CreateAudioReverb");
            p_createfx = (XACreateFx)GetProcAddress(xamod,"CreateFX");
        }
    }
    if (!hrtfmod) {
        hrtfmod = LoadLibraryA("hrtfapo.dll");
        if (hrtfmod) p_createhrtf = (XACreateHrtf)GetProcAddress(hrtfmod,"CreateHrtfApo");
    }
    if (!comtried) { comtried = 1; CoInitializeEx(NULL,COINIT_MULTITHREADED); }
}

/* ------------------------------ callbacks ------------------------------ */

typedef struct XaCb {
    const IXAudio2VoiceCallbackVtbl *lpVtbl;
    volatile LONG ps,pe,stream,bs,be,loop,err;
} XaCb;
static void STDMETHODCALLTYPE vps(IXAudio2VoiceCallback *t,UINT32 bytes) { XaCb *c=(XaCb*)t; (void)bytes; InterlockedIncrement(&c->ps); }
static void STDMETHODCALLTYPE vpe(IXAudio2VoiceCallback *t) { XaCb *c=(XaCb*)t; InterlockedIncrement(&c->pe); }
static void STDMETHODCALLTYPE vse(IXAudio2VoiceCallback *t) { XaCb *c=(XaCb*)t; InterlockedIncrement(&c->stream); }
static void STDMETHODCALLTYPE vbs(IXAudio2VoiceCallback *t,void *p) { XaCb *c=(XaCb*)t; (void)p; InterlockedIncrement(&c->bs); }
static void STDMETHODCALLTYPE vbe(IXAudio2VoiceCallback *t,void *p) { XaCb *c=(XaCb*)t; (void)p; InterlockedIncrement(&c->be); }
static void STDMETHODCALLTYPE vle(IXAudio2VoiceCallback *t,void *p) { XaCb *c=(XaCb*)t; (void)p; InterlockedIncrement(&c->loop); }
static void STDMETHODCALLTYPE vve(IXAudio2VoiceCallback *t,void *p,HRESULT hr) { XaCb *c=(XaCb*)t; (void)p; (void)hr; InterlockedIncrement(&c->err); }
static IXAudio2VoiceCallbackVtbl xa_cbvt = { vps,vpe,vse,vbs,vbe,vle,vve };
static XaCb xa_cb = { &xa_cbvt };

typedef struct XaEcb {
    const IXAudio2EngineCallbackVtbl *lpVtbl;
    volatile LONG ps,pe,err;
} XaEcb;
static void STDMETHODCALLTYPE eps(IXAudio2EngineCallback *t) { XaEcb *c=(XaEcb*)t; InterlockedIncrement(&c->ps); }
static void STDMETHODCALLTYPE epe(IXAudio2EngineCallback *t) { XaEcb *c=(XaEcb*)t; InterlockedIncrement(&c->pe); }
static void STDMETHODCALLTYPE ece(IXAudio2EngineCallback *t,HRESULT hr) { XaEcb *c=(XaEcb*)t; (void)hr; InterlockedIncrement(&c->err); }
static IXAudio2EngineCallbackVtbl xa_ecbvt = { eps,epe,ece };
static XaEcb xa_ecb = { &xa_ecbvt };

static void clear_callbacks(void) {
    xa_cb.ps=xa_cb.pe=xa_cb.stream=xa_cb.bs=xa_cb.be=xa_cb.loop=xa_cb.err=0;
    xa_ecb.ps=xa_ecb.pe=xa_ecb.err=0;
}

/* ------------------------------ state ------------------------------ */

static void destroy_voicep(void **pv) {
    if (*pv) {
        IXAudio2Voice_DestroyVoice((IXAudio2Voice *)*pv);
        *pv = NULL;
    }
}
static void close_voices(void) {
    for (int i=0;i<XA_SLOTS;i++) { destroy_voicep(&voices[i]); voicekind[i]=0; }
    if (master) { IXAudio2MasteringVoice_DestroyVoice(master); master=NULL; }
}
static void close_engine(void) {
    close_voices();
    if (xa) { IXAudio2_Release(xa); xa=NULL; }
}
static void release_fxall(void) {
    for (int i=0;i<XA_FX_SLOTS;i++) if (fx[i]) { IUnknown_Release(fx[i]); fx[i]=NULL; }
}
static void xaudio2_reset(void) {
    close_engine();
    release_fxall();
    clear_callbacks();
}

static int require_xa(void) {
    if (!xa) out("noxa\n");
    return xa != NULL;
}
static int slotnum(int i) {
    long s=num(i);
    if (bad || s<0 || s>=XA_SLOTS) { bad=1; return -1; }
    return (int)s;
}
static void **vref(const char *s) {
    if (!strcmp(s,"m")) return (void **)&master;
    char *e; long n=strtol(s,&e,10);
    if (*e || n<0 || n>=XA_SLOTS) return NULL;
    return &voices[n];
}
static void **varg(int i) {
    if (i>=ntok) { bad=1; return NULL; }
    void **r=vref(tok[i]);
    if (!r) bad=1;
    return r;
}
static int fxslot(int i) {
    long s=num(i);
    if (bad || s<0 || s>=XA_FX_SLOTS) { bad=1; return -1; }
    return (int)s;
}

/* ------------------------------ wave formats ------------------------------ */

static void fmtbase(WAVEFORMATEXTENSIBLE *x,WORD tag,WORD ch,DWORD rate,WORD bits) {
    memset(x,0,sizeof *x);
    x->Format.wFormatTag=tag;
    x->Format.nChannels=ch;
    x->Format.nSamplesPerSec=rate;
    x->Format.wBitsPerSample=bits;
    x->Format.nBlockAlign=(WORD)(ch*(bits/8));
    x->Format.nAvgBytesPerSec=rate*x->Format.nBlockAlign;
}
static void fmtext(WAVEFORMATEXTENSIBLE *x,WORD ch,DWORD rate,WORD bits,int flt) {
    fmtbase(x,WAVE_FORMAT_EXTENSIBLE,ch,rate,bits);
    x->Format.cbSize=22;
    x->Samples.wValidBitsPerSample=bits;
    x->dwChannelMask=ch==1?4:ch==2?3:0;
    x->SubFormat=flt?KZ_FLOAT_SUBTYPE:KZ_PCM_SUBTYPE;
}
static int wavefmt(const char *s,WAVEFORMATEXTENSIBLE *x) {
    /* wTAG-CH-RATE-BITS-ALIGN-AVG-CB, every field decimal or 0x..: a raw WAVEFORMATEX probe. */
    if (s[0]=='w' && s[1]>='0' && s[1]<='9') {
        unsigned long v[7];
        char *e=(char *)s+1;
        for (int i=0;i<7;i++) {
            v[i]=strtoul(e,&e,0);
            if (i<6 && *e!='-') return 0;
            if (i<6) e++;
        }
        if (*e) return 0;
        memset(x,0,sizeof *x);
        x->Format.wFormatTag=(WORD)v[0];
        x->Format.nChannels=(WORD)v[1];
        x->Format.nSamplesPerSec=(DWORD)v[2];
        x->Format.wBitsPerSample=(WORD)v[3];
        x->Format.nBlockAlign=(WORD)v[4];
        x->Format.nAvgBytesPerSec=(DWORD)v[5];
        x->Format.cbSize=(WORD)v[6];
        return 1;
    }
    if (!strcmp(s,"pcm8m8")) fmtbase(x,WAVE_FORMAT_PCM,1,8000,8);
    else if (!strcmp(s,"pcm8s44")) fmtbase(x,WAVE_FORMAT_PCM,2,44100,8);
    else if (!strcmp(s,"pcm16m22")) fmtbase(x,WAVE_FORMAT_PCM,1,22050,16);
    else if (!strcmp(s,"pcm16s44")) fmtbase(x,WAVE_FORMAT_PCM,2,44100,16);
    else if (!strcmp(s,"pcm16s48")) fmtbase(x,WAVE_FORMAT_PCM,2,48000,16);
    else if (!strcmp(s,"pcm16x8")) fmtbase(x,WAVE_FORMAT_PCM,8,48000,16);
    else if (!strcmp(s,"float32m44")) fmtbase(x,WAVE_FORMAT_IEEE_FLOAT,1,44100,32);
    else if (!strcmp(s,"float32s44")) fmtbase(x,WAVE_FORMAT_IEEE_FLOAT,2,44100,32);
    else if (!strcmp(s,"float32m48")) fmtbase(x,WAVE_FORMAT_IEEE_FLOAT,1,48000,32);
    else if (!strcmp(s,"float32s48")) fmtbase(x,WAVE_FORMAT_IEEE_FLOAT,2,48000,32);
    else if (!strcmp(s,"extpcm16s44")) fmtext(x,2,44100,16,0);
    else if (!strcmp(s,"extfloat32s44")) fmtext(x,2,44100,32,1);
    else if (!strcmp(s,"badtag")) fmtbase(x,0x55aa,2,44100,16);
    else if (!strcmp(s,"badch0")) fmtbase(x,WAVE_FORMAT_PCM,0,44100,16);
    else if (!strcmp(s,"badch65")) fmtbase(x,WAVE_FORMAT_PCM,65,44100,16);
    else if (!strcmp(s,"badrate0")) fmtbase(x,WAVE_FORMAT_PCM,2,0,16);
    else if (!strcmp(s,"badrate999")) fmtbase(x,WAVE_FORMAT_PCM,2,999,16);
    else if (!strcmp(s,"badrate200001")) fmtbase(x,WAVE_FORMAT_PCM,2,200001,16);
    else if (!strcmp(s,"badalign0")) { fmtbase(x,WAVE_FORMAT_PCM,2,44100,16); x->Format.nBlockAlign=0; }
    else if (!strcmp(s,"badalign3")) { fmtbase(x,WAVE_FORMAT_PCM,2,44100,16); x->Format.nBlockAlign=3; }
    else if (!strcmp(s,"badavg")) { fmtbase(x,WAVE_FORMAT_PCM,2,44100,16); x->Format.nAvgBytesPerSec=1; }
    else if (!strcmp(s,"badbits0")) { fmtbase(x,WAVE_FORMAT_PCM,2,44100,16); x->Format.wBitsPerSample=0; }
    else if (!strcmp(s,"badbits20")) fmtbase(x,WAVE_FORMAT_PCM,2,44100,20);
    else if (!strcmp(s,"badbits64")) fmtbase(x,WAVE_FORMAT_PCM,2,44100,64);
    else if (!strcmp(s,"badsub")) { fmtext(x,2,44100,32,1); memset(&x->SubFormat,0,sizeof x->SubFormat); }
    else if (!strcmp(s,"badcb")) { fmtext(x,2,44100,32,1); x->Format.cbSize=0; }
    else return 0;
    return 1;
}
static void printfmt(const WAVEFORMATEX *w) {
    out("%04x %u %lu %lu %u %u %u",w->wFormatTag,w->nChannels,w->nSamplesPerSec,w->nAvgBytesPerSec,w->nBlockAlign,w->wBitsPerSample,w->cbSize);
}

/* ------------------------------ sends and chains ------------------------------ */

static int parse_one_send(const char *s,IXAudio2Voice **v) {
    if (!strcmp(s,"m")) { *v=(IXAudio2Voice *)master; return 1; }
    if (s[0]=='v') {
        char *e; long n=strtol(s+1,&e,10);
        if (!*e && n>=0 && n<XA_SLOTS) { *v=(IXAudio2Voice *)voices[n]; return 1; }
    }
    return 0;
}
/* "null" (the default), "empty", or m/vN joined by '+'. */
static XAUDIO2_VOICE_SENDS *sendlist(const char *s,XAUDIO2_VOICE_SENDS *ls,XAUDIO2_SEND_DESCRIPTOR *d) {
    if (!strcmp(s,"null")) return NULL;
    memset(ls,0,sizeof *ls);
    ls->pSends=d;
    if (!strcmp(s,"empty")) return ls;
    if (!strcmp(s,"zero")) { ls->pSends=NULL; return ls; }
    char buf[80];
    strncpy(buf,s,sizeof buf-1); buf[sizeof buf-1]=0;
    int n=0;
    for (char *p=strtok(buf,"+"); p && n<4; p=strtok(NULL,"+")) {
        IXAudio2Voice *v=NULL;
        UINT32 flags=0;
        size_t z=strlen(p);
        if (z && (p[z-1]=='F' || p[z-1]=='X')) {
            flags=p[z-1]=='F'?0x80:0xffffffff;
            p[z-1]=0;
        }
        if (!parse_one_send(p,&v)) return (XAUDIO2_VOICE_SENDS *)-1;
        d[n].Flags=flags;
        d[n].pOutputVoice=v;
        n++;
    }
    ls->SendCount=n;
    return ls;
}
static XAUDIO2_VOICE_SENDS *sendarg(int i,XAUDIO2_VOICE_SENDS *ls,XAUDIO2_SEND_DESCRIPTOR *d) {
    if (i>=ntok) { bad=1; return NULL; }
    XAUDIO2_VOICE_SENDS *r=sendlist(tok[i],ls,d);
    if (r==(XAUDIO2_VOICE_SENDS *)-1) { bad=1; return NULL; }
    return r;
}

static XAUDIO2_EFFECT_CHAIN *chainarg(const char *s,XAUDIO2_EFFECT_CHAIN *c,XAUDIO2_EFFECT_DESCRIPTOR *d) {
    if (!strcmp(s,"null")) return NULL;
    memset(c,0,sizeof *c);
    c->pEffectDescriptors=d;
    if (!strcmp(s,"empty")) return c;
    char buf[80];
    strncpy(buf,s,sizeof buf-1); buf[sizeof buf-1]=0;
    int n=0;
    for (char *p=strtok(buf,"+"); p && n<4; p=strtok(NULL,"+")) {
        if (!strncmp(p,"fx",2)) {
            char *e;
            long k=strtol(p+2,&e,10);
            if (*e || k<0 || k>=XA_FX_SLOTS) return (XAUDIO2_EFFECT_CHAIN *)-1;
            d[n].pEffect=fx[k];
        } else if (!strcmp(p,"nullfx")) d[n].pEffect=NULL;
        else if (!strcmp(p,"xafx")) d[n].pEffect=(IUnknown *)xa;
        else return (XAUDIO2_EFFECT_CHAIN *)-1;
        d[n].InitialState=TRUE;
        d[n].OutputChannels=2;
        n++;
    }
    c->EffectCount=n;
    return c;
}

/* ------------------------------ engine ------------------------------ */

static void op_xa(void) {
    xa_load();
    close_engine();
    if (!p_createver) { out("xa none\n"); return; }
    UINT32 flags=(UINT32)num(1);
    XAUDIO2_PROCESSOR proc=(XAUDIO2_PROCESSOR)(ULONG)num(2);
    DWORD ver=(DWORD)num(3);
    if (bad) return;
    HRESULT hr=p_createver(&xa,flags,proc,ver);
    out("xa %08lx %d\n",hr,xa!=0);
    if (FAILED(hr) && xa) { IXAudio2_Release(xa); xa=NULL; }
}
static void op_xaqi(void) {
    if (!require_xa()) return;
    void *ext=NULL,*same=NULL;
    HRESULT he=IXAudio2_QueryInterface(xa,&KZ_IID_IXAudio2Extension,&ext);
    HRESULT hs=IXAudio2_QueryInterface(xa,&KZ_IID_IXAudio2,&same);
    out("xaqi %08lx %d %08lx %d\n",he,ext!=0,hs,same!=0);
    if (ext) IUnknown_Release((IUnknown *)ext);
    if (same) IUnknown_Release((IUnknown *)same);
}
static void op_xaquantum(void) {
    if (!require_xa()) return;
    void *ext=NULL;
    HRESULT hr=IXAudio2_QueryInterface(xa,&KZ_IID_IXAudio2Extension,&ext);
    if (FAILED(hr)) { out("xaquantum noext\n"); return; }
    UINT32 n=0,d=0;
    ((KzXaExtension *)ext)->lpVtbl->GetProcessingQuantum((KzXaExtension *)ext,&n,&d);
    out("xaquantum %lu %lu\n",(unsigned long)n,(unsigned long)d);
    IUnknown_Release((IUnknown *)ext);
}
static void op_xaprocessor(void) {
    if (!require_xa()) return;
    void *ext=NULL;
    HRESULT hr=IXAudio2_QueryInterface(xa,&KZ_IID_IXAudio2Extension,&ext);
    if (FAILED(hr)) { out("xaprocessor noext\n"); return; }
    XAUDIO2_PROCESSOR p=0;
    ((KzXaExtension *)ext)->lpVtbl->GetProcessor((KzXaExtension *)ext,&p);
    ULONG v=(ULONG)p;
    out("xaprocessor %08lx %d %d\n",v,v!=0,(v&(v-1))==0);
    IUnknown_Release((IUnknown *)ext);
}
static void op_xastart(void) { if (!require_xa()) return; HRESULT hr=IXAudio2_StartEngine(xa); out("xastart %08lx\n",hr); }
static void op_xastop(void) { if (!require_xa()) return; IXAudio2_StopEngine(xa); out("xastop ok\n"); }
static void op_xacommit(void) { if (!require_xa()) return; UINT32 opset=(UINT32)num(1); if (bad) return; HRESULT hr=IXAudio2_CommitChanges(xa,opset); out("xacommit %08lx\n",hr); }
static void op_xaperf(void) {
    if (!require_xa()) return;
    XAUDIO2_PERFORMANCE_DATA p;
    memset(&p,0xcc,sizeof p);
    IXAudio2_GetPerformanceData(xa,&p);
    out("xaperf %lu %lu %lu %lu\n",p.ActiveSourceVoiceCount,p.TotalSourceVoiceCount,p.ActiveSubmixVoiceCount,p.ActiveResamplerCount);
}
static void op_xadebug(void) {
    if (!require_xa()) return;
    XAUDIO2_DEBUG_CONFIGURATION d;
    memset(&d,0,sizeof d);
    d.TraceMask=(UINT32)num(1); d.BreakMask=(UINT32)num(2);
    if (bad) return;
    IXAudio2_SetDebugConfiguration(xa,&d,NULL);
    out("xadebug ok\n");
}
static void op_xareg(void) { if (!require_xa()) return; HRESULT hr=IXAudio2_RegisterForCallbacks(xa,(IXAudio2EngineCallback *)&xa_ecb); out("xareg %08lx\n",hr); }
static void op_xaunreg(void) { if (!require_xa()) return; IXAudio2_UnregisterForCallbacks(xa,(IXAudio2EngineCallback *)&xa_ecb); out("xaunreg ok\n"); }

/* ------------------------------ voice creation ------------------------------ */

static void op_xamaster(void) {
    if (!require_xa()) return;
    UINT32 ch=(UINT32)num(1),rate=(UINT32)num(2),flags=(UINT32)num(3),cat=(UINT32)num(4);
    XAUDIO2_EFFECT_CHAIN c,*pc=NULL;
    XAUDIO2_EFFECT_DESCRIPTOR d[4];
    if (ntok>5) pc=chainarg(tok[5],&c,d);
    if (bad || pc==(XAUDIO2_EFFECT_CHAIN *)-1) { bad=1; return; }
    HRESULT hr=IXAudio2_CreateMasteringVoice(xa,&master,ch,rate,flags,NULL,pc,(AUDIO_STREAM_CATEGORY)cat);
    out("xamaster %08lx %d\n",hr,master!=0);
}
typedef HRESULT (STDMETHODCALLTYPE *XaChannelMaskFn)(void *,DWORD *);
static HRESULT master_channel_mask(IXAudio2MasteringVoice *voice,DWORD *mask) {
    void **vt=*(void ***)voice;
    return ((XaChannelMaskFn)vt[19])(voice,mask);
}
static void op_xamask(void) {
    if (!master) { out("nomaster\n"); return; }
    DWORD mask=0xcccccccc;
    HRESULT hr=master_channel_mask(master,&mask);
    out("xamask %08lx %08lx\n",hr,mask);
}
static void op_xasub(void) {
    if (!require_xa()) return;
    int s=slotnum(1); if (s<0) return;
    UINT32 ch=(UINT32)num(2),rate=(UINT32)num(3),flags=(UINT32)num(4),stage=(UINT32)num(5);
    XAUDIO2_VOICE_SENDS ls,*ps;
    XAUDIO2_SEND_DESCRIPTOR sd[4];
    ps=sendarg(6,&ls,sd);
    XAUDIO2_EFFECT_CHAIN c,*pc=NULL;
    XAUDIO2_EFFECT_DESCRIPTOR ed[4];
    if (ntok>7) pc=chainarg(tok[7],&c,ed);
    if (bad || pc==(XAUDIO2_EFFECT_CHAIN *)-1) { bad=1; return; }
    destroy_voicep(&voices[s]); voicekind[s]=0;
    HRESULT hr=IXAudio2_CreateSubmixVoice(xa,(IXAudio2SubmixVoice **)&voices[s],ch,rate,flags,stage,ps,pc);
    if (voices[s]) voicekind[s]=2;
    out("xasub %d %08lx %d\n",s,hr,voices[s]!=0);
}
static void op_xasrc(void) {
    if (!require_xa()) return;
    int s=slotnum(1); if (s<0 || ntok<7) { bad=1; return; }
    WAVEFORMATEXTENSIBLE w;
    if (!wavefmt(tok[2],&w)) { bad=1; return; }
    UINT32 flags=(UINT32)num(3);
    union { UINT32 u; float f; } ratio;
    ratio.u=(UINT32)num(4);
    int cb=is(5,"cb");
    if (!cb && !is(5,"nocb")) { bad=1; return; }
    XAUDIO2_VOICE_SENDS ls,*ps;
    XAUDIO2_SEND_DESCRIPTOR sd[4];
    ps=sendarg(6,&ls,sd);
    XAUDIO2_EFFECT_CHAIN c,*pc=NULL;
    XAUDIO2_EFFECT_DESCRIPTOR ed[4];
    if (ntok>7) pc=chainarg(tok[7],&c,ed);
    if (bad || pc==(XAUDIO2_EFFECT_CHAIN *)-1) { bad=1; return; }
    destroy_voicep(&voices[s]); voicekind[s]=0;
    HRESULT hr=IXAudio2_CreateSourceVoice(xa,(IXAudio2SourceVoice **)&voices[s],(WAVEFORMATEX *)&w,flags,ratio.f,cb?(IXAudio2VoiceCallback *)&xa_cb:NULL,ps,pc);
    if (voices[s]) voicekind[s]=1;
    out("xasrc %d %08lx %d\n",s,hr,voices[s]!=0);
}

/* ------------------------------ common voice operations ------------------------------ */

static IXAudio2Voice *voice_at(int i) {
    void **p=varg(i);
    if (!p) return NULL;
    if (!*p) out("novoice\n");
    return (IXAudio2Voice *)*p;
}
static void op_xavdetails(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    XAUDIO2_VOICE_DETAILS d;
    memset(&d,0xcc,sizeof d);
    IXAudio2Voice_GetVoiceDetails(v,&d);
    out("xavdetails %08lx %08lx %lu %lu\n",d.CreationFlags,d.ActiveFlags,d.InputChannels,d.InputSampleRate);
}
static void op_xavoutvoices(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    XAUDIO2_VOICE_SENDS ls,*ps;
    XAUDIO2_SEND_DESCRIPTOR sd[4];
    ps=sendarg(2,&ls,sd);
    if (bad) return;
    HRESULT hr=IXAudio2Voice_SetOutputVoices(v,ps);
    out("xavoutvoices %08lx\n",hr);
}
static void op_xadestroy(void) {
    void **p=varg(1); if (!p) return;
    destroy_voicep(p);
    out("xadestroy ok\n");
}
static float floatarg(int i) { union { UINT32 u; float f; } x; x.u=(UINT32)num(i); return x.f; }
static void printfloat(float x) { union { float f; UINT32 u; } v; v.f=x; out("%08x",v.u); }
static void op_xavol(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    float x=floatarg(2); UINT32 op=(UINT32)num(3); if (bad) return;
    HRESULT hr=IXAudio2Voice_SetVolume(v,x,op);
    out("xavol %08lx\n",hr);
}
static void op_xavolget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    float x=0; IXAudio2Voice_GetVolume(v,&x);
    out("xavolget "); printfloat(x); out("\n");
}
static void op_xachvol(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    int n=(int)num(2); UINT32 op=(UINT32)num(3);
    float a[16];
    if (bad || n<0 || n>16 || ntok<4+n) { bad=1; return; }
    for (int i=0;i<n;i++) a[i]=floatarg(4+i);
    if (bad) return;
    HRESULT hr=IXAudio2Voice_SetChannelVolumes(v,n,a,op);
    out("xachvol %08lx\n",hr);
}
static void op_xachvolget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    int n=(int)num(2); if (bad || n<0 || n>16) { bad=1; return; }
    float a[16]; for (int i=0;i<n;i++) a[i]=-999.0f;
    IXAudio2Voice_GetChannelVolumes(v,n,a);
    out("xachvolget");
    for (int i=0;i<n;i++) { out(" "); printfloat(a[i]); }
    out("\n");
}
static void op_xafilter(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    XAUDIO2_FILTER_PARAMETERS p;
    p.Type=(XAUDIO2_FILTER_TYPE)num(2); p.Frequency=floatarg(3); p.OneOverQ=floatarg(4);
    UINT32 op=(UINT32)num(5); if (bad) return;
    HRESULT hr=IXAudio2Voice_SetFilterParameters(v,&p,op);
    out("xafilter %08lx\n",hr);
}
static void op_xafilterget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    XAUDIO2_FILTER_PARAMETERS p; memset(&p,0xcc,sizeof p);
    IXAudio2Voice_GetFilterParameters(v,&p);
    out("xafilterget %lu ",(unsigned long)p.Type); printfloat(p.Frequency); out(" "); printfloat(p.OneOverQ); out("\n");
}
static void op_xaoutfilter(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    IXAudio2Voice *d=voice_at(2); if (!d) return;
    XAUDIO2_FILTER_PARAMETERS p;
    p.Type=(XAUDIO2_FILTER_TYPE)num(3); p.Frequency=floatarg(4); p.OneOverQ=floatarg(5);
    UINT32 op=(UINT32)num(6); if (bad) return;
    HRESULT hr=IXAudio2Voice_SetOutputFilterParameters(v,d,&p,op);
    out("xaoutfilter %08lx\n",hr);
}
static void op_xaoutfilterget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    IXAudio2Voice *d=voice_at(2); if (!d) return;
    XAUDIO2_FILTER_PARAMETERS p; memset(&p,0xcc,sizeof p);
    IXAudio2Voice_GetOutputFilterParameters(v,d,&p);
    out("xaoutfilterget %lu ",(unsigned long)p.Type); printfloat(p.Frequency); out(" "); printfloat(p.OneOverQ); out("\n");
}
static void op_xaoutmatrix(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    IXAudio2Voice *d=voice_at(2); if (!d) return;
    int sc=(int)num(3),dc=(int)num(4); UINT32 op=(UINT32)num(5);
    float a[64];
    if (bad || sc<0 || dc<0 || sc*dc>64 || ntok<6+sc*dc) { bad=1; return; }
    for (int i=0;i<sc*dc;i++) a[i]=floatarg(6+i);
    if (bad) return;
    HRESULT hr=IXAudio2Voice_SetOutputMatrix(v,d,sc,dc,a,op);
    out("xaoutmatrix %08lx\n",hr);
}
static void op_xaoutmatrixget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    IXAudio2Voice *d=voice_at(2); if (!d) return;
    int sc=(int)num(3),dc=(int)num(4);
    if (bad || sc<0 || dc<0 || sc*dc>64) { bad=1; return; }
    float a[64]; for (int i=0;i<sc*dc;i++) a[i]=-999.0f;
    IXAudio2Voice_GetOutputMatrix(v,d,sc,dc,a);
    out("xaoutmatrixget");
    for (int i=0;i<sc*dc;i++) { out(" "); printfloat(a[i]); }
    out("\n");
}

/* ------------------------------ effect chains on voices ------------------------------ */

static void op_xachain(void) {
    IXAudio2Voice *v=voice_at(1); if (!v || ntok<4) { if (!bad) bad=1; return; }
    XAUDIO2_EFFECT_CHAIN c,*pc;
    XAUDIO2_EFFECT_DESCRIPTOR d[4];
    pc=chainarg(tok[2],&c,d);
    if (pc==(XAUDIO2_EFFECT_CHAIN *)-1) { bad=1; return; }
    if (pc && c.EffectCount) {
        for (UINT32 i=0;i<c.EffectCount;i++) {
            d[i].InitialState=(UINT32)num(3);
            d[i].OutputChannels=(UINT32)num(4);
        }
    }
    if (bad) return;
    HRESULT hr=IXAudio2Voice_SetEffectChain(v,pc);
    out("xachain %08lx\n",hr);
}
static void op_xafxenable(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 idx=(UINT32)num(2),op=(UINT32)num(3); if (bad) return;
    HRESULT hr=is(0,"xafxenable")?IXAudio2Voice_EnableEffect(v,idx,op):IXAudio2Voice_DisableEffect(v,idx,op);
    out("%s %08lx\n",tok[0],hr);
}
static void op_xafxstate(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 idx=(UINT32)num(2); if (bad) return;
    BOOL on=99;
    IXAudio2Voice_GetEffectState(v,idx,&on);
    out("xafxstate %ld\n",(long)on);
}
static int hexbytes(const char *s,BYTE *outb,int max) {
    int n=(int)strlen(s);
    if (!strcmp(s,"-")) return 0;
    if (n%2 || n/2>max) return -1;
    for (int i=0;i<n/2;i++) {
        char h=s[2*i],l=s[2*i+1];
        int hv=h>='0'&&h<='9'?h-'0':h>='a'&&h<='f'?h-'a'+10:h>='A'&&h<='F'?h-'A'+10:-1;
        int lv=l>='0'&&l<='9'?l-'0':l>='a'&&l<='f'?l-'a'+10:l>='A'&&l<='F'?l-'A'+10:-1;
        if (hv<0||lv<0) return -1;
        outb[i]=(BYTE)(hv*16+lv);
    }
    return n/2;
}
static void printhex(const BYTE *p,int n) { if (!n) out("-"); else for (int i=0;i<n;i++) out("%02x",p[i]); }
static void op_xavfxparamset(void) {
    IXAudio2Voice *v=voice_at(1); if (!v || ntok<5) { bad=1; return; }
    UINT32 idx=(UINT32)num(2),op=(UINT32)num(4);
    BYTE b[256]; int n=hexbytes(tok[3],b,sizeof b);
    if (bad || n<0) { bad=1; return; }
    HRESULT hr=IXAudio2Voice_SetEffectParameters(v,idx,b,n,op);
    out("xavfxparamset %08lx\n",hr);
}
static void op_xavfxparamget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 idx=(UINT32)num(2),sz=(UINT32)num(3); if (bad || sz>256) { bad=1; return; }
    BYTE b[256]; memset(b,0xcc,sizeof b);
    HRESULT hr=IXAudio2Voice_GetEffectParameters(v,idx,b,sz);
    out("xavfxparamget %08lx ",hr); printhex(b,(int)sz); out("\n");
}

/* ------------------------------ source voices ------------------------------ */

static void op_xasstart(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 fl=(UINT32)num(2),op=(UINT32)num(3); if (bad) return;
    HRESULT hr=IXAudio2SourceVoice_Start((IXAudio2SourceVoice *)v,fl,op);
    out("xasstart %08lx\n",hr);
}
static void op_xasstop(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 fl=(UINT32)num(2),op=(UINT32)num(3); if (bad) return;
    HRESULT hr=IXAudio2SourceVoice_Stop((IXAudio2SourceVoice *)v,fl,op);
    out("xasstop %08lx\n",hr);
}
static void op_xassubmit(void) {
    IXAudio2Voice *v=voice_at(1); if (!v || ntok<10) { bad=1; return; }
    XAUDIO2_BUFFER b;
    memset(&b,0,sizeof b);
    b.Flags=(UINT32)num(2);
    b.AudioBytes=(UINT32)num(3);
    b.PlayBegin=(UINT32)num(4);
    b.PlayLength=(UINT32)num(5);
    b.LoopBegin=(UINT32)num(6);
    b.LoopLength=(UINT32)num(7);
    b.LoopCount=(UINT32)num(8);
    UINT32 ctx=(UINT32)num(9);
    if (bad || b.AudioBytes>sizeof audio_mem) { bad=1; return; }
    b.pAudioData=audio_mem;
    b.pContext=(void *)(uintptr_t)ctx;
    HRESULT hr=IXAudio2SourceVoice_SubmitSourceBuffer((IXAudio2SourceVoice *)v,&b,NULL);
    out("xassubmit %08lx\n",hr);
}
static void op_xassubmitnull(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    XAUDIO2_BUFFER b;
    memset(&b,0,sizeof b);
    b.AudioBytes=4;
    HRESULT hr;
    if (is(2,"buffer")) hr=IXAudio2SourceVoice_SubmitSourceBuffer((IXAudio2SourceVoice *)v,NULL,NULL);
    else if (is(2,"data")) hr=IXAudio2SourceVoice_SubmitSourceBuffer((IXAudio2SourceVoice *)v,&b,NULL);
    else { bad=1; return; }
    out("xassubmitnull %08lx\n",hr);
}
static void op_xasstate(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 fl=(UINT32)num(2); if (bad) return;
    XAUDIO2_VOICE_STATE st;
    memset(&st,0xcc,sizeof st);
    IXAudio2SourceVoice_GetState((IXAudio2SourceVoice *)v,&st,fl);
    out("xasstate %lu %lu %lu\n",(unsigned long)(uintptr_t)st.pCurrentBufferContext,st.BuffersQueued,(unsigned long)st.SamplesPlayed);
}
static void op_xasflush(void) { IXAudio2Voice *v=voice_at(1); if (!v) return; HRESULT hr=IXAudio2SourceVoice_FlushSourceBuffers((IXAudio2SourceVoice *)v); out("xasflush %08lx\n",hr); }
static void op_xasdisc(void) { IXAudio2Voice *v=voice_at(1); if (!v) return; HRESULT hr=IXAudio2SourceVoice_Discontinuity((IXAudio2SourceVoice *)v); out("xasdisc %08lx\n",hr); }
static void op_xasexitloop(void) { IXAudio2Voice *v=voice_at(1); if (!v) return; UINT32 op=(UINT32)num(2); if (bad) return; HRESULT hr=IXAudio2SourceVoice_ExitLoop((IXAudio2SourceVoice *)v,op); out("xasexitloop %08lx\n",hr); }
static void op_xasfreq(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    float x=floatarg(2); UINT32 op=(UINT32)num(3); if (bad) return;
    HRESULT hr=IXAudio2SourceVoice_SetFrequencyRatio((IXAudio2SourceVoice *)v,x,op);
    out("xasfreq %08lx\n",hr);
}
static void op_xasfreqget(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    float x=0; IXAudio2SourceVoice_GetFrequencyRatio((IXAudio2SourceVoice *)v,&x);
    out("xasfreqget "); printfloat(x); out("\n");
}
static void op_xassamplerate(void) {
    IXAudio2Voice *v=voice_at(1); if (!v) return;
    UINT32 rate=(UINT32)num(2); if (bad) return;
    HRESULT hr=IXAudio2SourceVoice_SetSourceSampleRate((IXAudio2SourceVoice *)v,rate);
    out("xassamplerate %08lx\n",hr);
}

/* ------------------------------ XAPO objects ------------------------------ */

static void op_xafxmake(void) {
    xa_load();
    int s=fxslot(1); if (s<0 || ntok<3) { bad=1; return; }
    if (fx[s]) { IUnknown_Release(fx[s]); fx[s]=NULL; }
    HRESULT hr=E_FAIL;
    const char *k=tok[2];
    if (!strcmp(k,"meter")) {
        if (!p_createmeter) { out("xafxmake none\n"); return; }
        hr=p_createmeter(&fx[s]);
    } else if (!strcmp(k,"areverb")) {
        if (!p_createreverb) { out("xafxmake none\n"); return; }
        hr=p_createreverb(&fx[s]);
    } else if (!strcmp(k,"hrtf")) {
        if (!p_createhrtf) { out("xafxmake none\n"); return; }
        IXAPO *x=NULL;
        HrtfDistanceDecay decay={0,12.0f,-96.0f,1.0f,3.402823466e38f};
        struct { HrtfDirectivity d; float first,second; } dir;
        memset(&dir,0,sizeof dir);
        dir.d.type=0;
        dir.d.scaling=1.0f;
        dir.first=1.0f;   /* cardioid order or cone inner angle */
        dir.second=2.0f;  /* cone outer angle */
        const char *mode=ntok>3?tok[3]:"natural";
        int nullinit=!strcmp(mode,"null");
        if (!strcmp(mode,"custom")) decay.type=1;
        else if (!strcmp(mode,"baddecay")) decay.type=99;
        else if (!strcmp(mode,"cardioid")) dir.d.type=1;
        else if (!strcmp(mode,"cone")) dir.d.type=2;
        else if (!strcmp(mode,"baddir")) dir.d.type=99;
        else if (strcmp(mode,"natural") && strcmp(mode,"null")) { bad=1; return; }
        HrtfApoInit init={&decay,&dir.d};
        hr=p_createhrtf(nullinit?NULL:&init,&x);
        fx[s]=(IUnknown *)x;
    } else {
        const GUID *g=NULL;
        if (!strcmp(k,"eq")) g=&KZ_CLSID_FXEQ;
        else if (!strcmp(k,"limiter")) g=&KZ_CLSID_FXMasteringLimiter;
        else if (!strcmp(k,"fxreverb")) g=&KZ_CLSID_FXReverb;
        else if (!strcmp(k,"echo")) g=&KZ_CLSID_FXEcho;
        else if (!strcmp(k,"meterclsid")) g=&KZ_CLSID_AudioVolumeMeter;
        else if (!strcmp(k,"areverbclsid")) g=&KZ_CLSID_AudioReverb;
        else if (!strcmp(k,"zero")) { static const GUID z; g=&z; }
        else { bad=1; return; }
        if (!p_createfx) { out("xafxmake none\n"); return; }
        BYTE initb[256], *initp=NULL;
        int initn=0;
        if (ntok>3) {
            initn=hexbytes(tok[3],initb,sizeof initb);
            if (initn<0) { bad=1; return; }
            initp=initn?initb:NULL;
        }
        hr=p_createfx(g,&fx[s],initp,initn);
    }
    out("xafxmake %d %08lx %d\n",s,hr,fx[s]!=0);
}
static IXAPO *fx_xapo(int s) {
    if (!fx[s]) return NULL;
    IXAPO *x=NULL;
    HRESULT hr=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPO,(void **)&x);
    if (FAILED(hr)) return NULL;
    return x;
}
static void op_xafxqi(void) {
    int s=fxslot(1); if (s<0) return;
    if (!fx[s]) { out("nofx\n"); return; }
    void *a=NULL,*p=NULL,*h=NULL;
    HRESULT ha=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPO,&a);
    HRESULT hp=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOParameters,&p);
    HRESULT hh=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOHrtfParameters,&h);
    out("xafxqi %08lx %d %08lx %d %08lx %d\n",ha,a!=0,hp,p!=0,hh,h!=0);
    if (a) IUnknown_Release((IUnknown *)a);
    if (p) IUnknown_Release((IUnknown *)p);
    if (h) IUnknown_Release((IUnknown *)h);
}
static void wideascii(const WCHAR *w,char *a,int n) {
    int i;
    for (i=0;i<n-1 && w[i];i++) a[i]=w[i]>=32&&w[i]<127?(char)w[i]:'?';
    a[i]=0;
}
static void op_xafxreg(void) {
    int s=fxslot(1); if (s<0) return;
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    XAPO_REGISTRATION_PROPERTIES *p=NULL;
    HRESULT hr=KzXapo_GetRegistrationProperties(x,&p);
    if (p) {
        char name[128];
        wideascii(p->FriendlyName,name,sizeof name);
        out("xafxreg %08lx %lu %lu %08lx %lu %lu %lu %lu %s\n",hr,p->MajorVersion,p->MinorVersion,p->Flags,p->MinInputBufferCount,p->MaxInputBufferCount,p->MinOutputBufferCount,p->MaxOutputBufferCount,name);
        CoTaskMemFree(p);
    } else out("xafxreg %08lx null\n",hr);
    KzXapo_Release(x);
}
static void op_xafxfmt(void) {
    int s=fxslot(1); if (s<0 || ntok<5) { bad=1; return; }
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    WAVEFORMATEXTENSIBLE in,outf,*sup=NULL;
    if (!wavefmt(tok[3],&in)||!wavefmt(tok[4],&outf)) { bad=1; KzXapo_Release(x); return; }
    HRESULT hr;
    if (is(2,"in")) hr=KzXapo_IsInputFormatSupported(x,(WAVEFORMATEX *)&outf,(WAVEFORMATEX *)&in,(WAVEFORMATEX **)&sup);
    else if (is(2,"out")) hr=KzXapo_IsOutputFormatSupported(x,(WAVEFORMATEX *)&in,(WAVEFORMATEX *)&outf,(WAVEFORMATEX **)&sup);
    else { bad=1; KzXapo_Release(x); return; }
    out("xafxfmt %08lx ",hr);
    if (sup) { printfmt((WAVEFORMATEX *)sup); CoTaskMemFree(sup); }
    else out("null");
    out("\n");
    KzXapo_Release(x);
}
static void op_xafxinit(void) {
    int s=fxslot(1); if (s<0 || ntok<3) { bad=1; return; }
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    BYTE b[256]; int n=hexbytes(tok[2],b,sizeof b);
    if (n<0) { bad=1; KzXapo_Release(x); return; }
    HRESULT hr=KzXapo_Initialize(x,n?b:NULL,n);
    out("xafxinit %08lx\n",hr);
    KzXapo_Release(x);
}
static void op_xafxreset(void) {
    int s=fxslot(1); if (s<0) return;
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    KzXapo_Reset(x);
    out("xafxreset ok\n");
    KzXapo_Release(x);
}
static void op_xafxlock(void) {
    int s=fxslot(1); if (s<0 || ntok<5) { bad=1; return; }
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    WAVEFORMATEXTENSIBLE in,outf;
    if (!wavefmt(tok[2],&in)||!wavefmt(tok[3],&outf)) { bad=1; KzXapo_Release(x); return; }
    KzXapoLock ip={(WAVEFORMATEX *)&in,(UINT32)num(4)};
    KzXapoLock op={(WAVEFORMATEX *)&outf,(UINT32)num(4)};
    if (bad) { KzXapo_Release(x); return; }
    HRESULT hr=KzXapo_LockForProcess(x,1,&ip,1,&op);
    out("xafxlock %08lx\n",hr);
    KzXapo_Release(x);
}
static void op_xafxunlock(void) {
    int s=fxslot(1); if (s<0) return;
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    KzXapo_UnlockForProcess(x);
    out("xafxunlock ok\n");
    KzXapo_Release(x);
}
static void op_xafxcalc(void) {
    int s=fxslot(1); if (s<0 || ntok<4) { bad=1; return; }
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    UINT32 n=(UINT32)num(3),r=0;
    if (bad) { KzXapo_Release(x); return; }
    if (is(2,"in")) r=KzXapo_CalcInputFrames(x,n);
    else if (is(2,"out")) r=KzXapo_CalcOutputFrames(x,n);
    else bad=1;
    if (!bad) out("xafxcalc %lu\n",(unsigned long)r);
    KzXapo_Release(x);
}
static void op_xafxproc(void) {
    int s=fxslot(1); if (s<0 || ntok<5) { bad=1; return; }
    IXAPO *x=fx_xapo(s);
    if (!x) { out("noxapo\n"); return; }
    UINT32 frames=(UINT32)num(2);
    int enabled=(int)num(4);
    if (bad || frames>16) { bad=1; KzXapo_Release(x); return; }
    float inb[64],outb[64];
    memset(inb,0,sizeof inb); memset(outb,0xcc,sizeof outb);
    if (is(3,"pattern")) for (int i=0;i<64;i++) inb[i]=(i%5-2)*0.25f;
    else if (!is(3,"silent")) { bad=1; KzXapo_Release(x); return; }
    XAPO_PROCESS_BUFFER_PARAMETERS ip={inb,is(3,"silent")?XAPO_BUFFER_SILENT:XAPO_BUFFER_VALID,frames};
    XAPO_PROCESS_BUFFER_PARAMETERS op={inb,XAPO_BUFFER_SILENT,frames};
    KzXapo_Process(x,1,&ip,1,&op,enabled);
    out("xafxproc %lu",(unsigned long)op.BufferFlags);
    for (int i=0;i<8;i++) { out(" "); printfloat(inb[i]); }
    out("\n");
    KzXapo_Release(x);
}
typedef struct XaMeterLevels { float *peak,*rms; UINT32 channels; } XaMeterLevels;
static void op_xafxmeterlevels(void) {
    int s=fxslot(1); if (s<0 || ntok<3) { bad=1; return; }
    UINT32 n=(UINT32)num(2); if (bad || n>16) { bad=1; return; }
    if (!fx[s]) { out("nofx\n"); return; }
    IXAPOParameters *p=NULL;
    HRESULT q=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOParameters,(void **)&p);
    if (FAILED(q)) { out("xafxmeterlevels noparams\n"); return; }
    float peak[16],rms[16];
    for (int i=0;i<16;i++) peak[i]=rms[i]=-999.0f;
    XaMeterLevels ml={peak,rms,n};
    KzXapoParameters_GetParameters(p,&ml,sizeof ml);
    out("xafxmeterlevels");
    for (UINT32 i=0;i<n;i++) { out(" "); printfloat(peak[i]); }
    for (UINT32 i=0;i<n;i++) { out(" "); printfloat(rms[i]); }
    out("\n");
    KzXapoParameters_Release(p);
}
static void op_xafxparamset(void) {
    int s=fxslot(1); if (s<0 || ntok<3) { bad=1; return; }
    if (!fx[s]) { out("nofx\n"); return; }
    IXAPOParameters *p=NULL;
    HRESULT q=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOParameters,(void **)&p);
    if (FAILED(q)) { out("xafxparamset noparams\n"); return; }
    BYTE b[256]; int n=hexbytes(tok[2],b,sizeof b);
    if (n<0) { bad=1; KzXapoParameters_Release(p); return; }
    KzXapoParameters_SetParameters(p,b,n);
    out("xafxparamset ok\n");
    KzXapoParameters_Release(p);
}
static void op_xafxparamget(void) {
    int s=fxslot(1); if (s<0) return;
    UINT32 sz=(UINT32)num(2); if (bad || sz>256) { bad=1; return; }
    if (!fx[s]) { out("nofx\n"); return; }
    IXAPOParameters *p=NULL;
    HRESULT q=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOParameters,(void **)&p);
    if (FAILED(q)) { out("xafxparamget noparams\n"); return; }
    BYTE b[256]; memset(b,0xcc,sizeof b);
    KzXapoParameters_GetParameters(p,b,sz);
    out("xafxparamget "); printhex(b,(int)sz); out("\n");
    KzXapoParameters_Release(p);
}
static void op_xahrtfset(void) {
    int s=fxslot(1); if (s<0 || ntok<3) { bad=1; return; }
    if (!fx[s]) { out("nofx\n"); return; }
    IXAPOHrtfParameters *p=NULL;
    HRESULT q=IUnknown_QueryInterface(fx[s],&KZ_IID_IXAPOHrtfParameters,(void **)&p);
    if (FAILED(q)) { out("xahrtfset noparams\n"); return; }
    HRESULT hr=E_FAIL;
    if (is(2,"pos")) {
        HrtfPosition pos={floatarg(3),floatarg(4),floatarg(5)};
        if (bad) { p->lpVtbl->Release(p); return; }
        hr=p->lpVtbl->SetSourcePosition(p,&pos);
    } else if (is(2,"orient")) {
        HrtfOrientation o;
        for (int i=0;i<9;i++) o.element[i]=(i%4)==0?1.0f:0.0f;
        hr=p->lpVtbl->SetSourceOrientation(p,&o);
    } else if (is(2,"gain")) {
        hr=p->lpVtbl->SetSourceGain(p,floatarg(3));
    } else if (is(2,"env")) {
        hr=p->lpVtbl->SetEnvironment(p,(int)num(3));
    } else bad=1;
    if (!bad) out("xahrtfset %08lx\n",hr);
    p->lpVtbl->Release(p);
}

/* ------------------------------ asynchronous control ------------------------------ */

static void op_xasleep(void) {
    long ms=num(1);
    if (bad || ms<0 || ms>5000) { bad=1; return; }
    Sleep((DWORD)ms);
    out("xasleep ok\n");
}
static void op_xacb(void) {
    out("xacb %d %d %ld %d %d %ld %ld %ld %ld %ld\n",
        xa_ecb.ps!=0,xa_ecb.pe!=0,xa_ecb.err,
        xa_cb.ps!=0,xa_cb.pe!=0,xa_cb.bs,xa_cb.be,xa_cb.loop,xa_cb.stream,xa_cb.err);
}

const struct kz_op xaudio2_ops[] = {
    { "xa", op_xa }, { "xaqi", op_xaqi }, { "xaquantum", op_xaquantum }, { "xaprocessor", op_xaprocessor },
    { "xastart", op_xastart }, { "xastop", op_xastop }, { "xacommit", op_xacommit }, { "xaperf", op_xaperf },
    { "xadebug", op_xadebug }, { "xareg", op_xareg }, { "xaunreg", op_xaunreg },
    { "xamaster", op_xamaster }, { "xamask", op_xamask }, { "xasub", op_xasub }, { "xasrc", op_xasrc },
    { "xavdetails", op_xavdetails }, { "xavoutvoices", op_xavoutvoices }, { "xadestroy", op_xadestroy },
    { "xavol", op_xavol }, { "xavolget", op_xavolget }, { "xachvol", op_xachvol }, { "xachvolget", op_xachvolget },
    { "xafilter", op_xafilter }, { "xafilterget", op_xafilterget }, { "xaoutfilter", op_xaoutfilter }, { "xaoutfilterget", op_xaoutfilterget },
    { "xaoutmatrix", op_xaoutmatrix }, { "xaoutmatrixget", op_xaoutmatrixget },
    { "xachain", op_xachain }, { "xafxenable", op_xafxenable }, { "xafxdisable", op_xafxenable }, { "xafxstate", op_xafxstate },
    { "xavfxparamset", op_xavfxparamset }, { "xavfxparamget", op_xavfxparamget },
    { "xasstart", op_xasstart }, { "xasstop", op_xasstop }, { "xassubmit", op_xassubmit }, { "xassubmitnull", op_xassubmitnull },
    { "xasstate", op_xasstate }, { "xasflush", op_xasflush }, { "xasdisc", op_xasdisc }, { "xasexitloop", op_xasexitloop },
    { "xasfreq", op_xasfreq }, { "xasfreqget", op_xasfreqget }, { "xassamplerate", op_xassamplerate },
    { "xafxmake", op_xafxmake }, { "xafxqi", op_xafxqi }, { "xafxreg", op_xafxreg }, { "xafxfmt", op_xafxfmt },
    { "xafxinit", op_xafxinit }, { "xafxreset", op_xafxreset }, { "xafxlock", op_xafxlock }, { "xafxunlock", op_xafxunlock },
    { "xafxcalc", op_xafxcalc }, { "xafxproc", op_xafxproc }, { "xafxmeterlevels", op_xafxmeterlevels }, { "xafxparamset", op_xafxparamset }, { "xafxparamget", op_xafxparamget },
    { "xahrtfset", op_xahrtfset }, { "xasleep", op_xasleep }, { "xacb", op_xacb },
    { 0 }
};
const struct kz_api xaudio2_api = { "xaudio2", xaudio2_ops, xaudio2_reset };
