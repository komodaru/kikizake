#![cfg(windows)]
#![allow(unused_variables)]
#![allow(raw_borrows_via_references)]

use std::sync::atomic::{AtomicUsize, Ordering};
use windows::Win32::UI::Animation::*;
use windows_core::{ComObject, Interface, implement};

#[implement(
    IUIAnimationInterpolator,
    IUIAnimationInterpolator2,
    IUIAnimationLoopIterationChangeHandler2,
    IUIAnimationManager,
    IUIAnimationManager2,
    IUIAnimationManagerEventHandler,
    IUIAnimationManagerEventHandler2,
    IUIAnimationPrimitiveInterpolation,
    IUIAnimationPriorityComparison,
    IUIAnimationPriorityComparison2,
    IUIAnimationStoryboard,
    IUIAnimationStoryboard2,
    IUIAnimationStoryboardEventHandler,
    IUIAnimationStoryboardEventHandler2,
    IUIAnimationTimer,
    IUIAnimationTimerClientEventHandler,
    IUIAnimationTimerEventHandler,
    IUIAnimationTimerUpdateHandler,
    IUIAnimationTransition,
    IUIAnimationTransition2,
    IUIAnimationTransitionFactory,
    IUIAnimationTransitionFactory2,
    IUIAnimationTransitionLibrary,
    IUIAnimationTransitionLibrary2,
    IUIAnimationVariable,
    IUIAnimationVariable2,
    IUIAnimationVariableChangeHandler,
    IUIAnimationVariableChangeHandler2,
    IUIAnimationVariableCurveChangeHandler2,
    IUIAnimationVariableIntegerChangeHandler,
    IUIAnimationVariableIntegerChangeHandler2
)]
#[derive(Default)]
struct AnimationContractMock {
    invocations: AtomicUsize,
}

impl AnimationContractMock_Impl {
    fn not_implemented<T>(&self) -> windows_core::Result<T> {
        self.invocations.fetch_add(1, Ordering::Relaxed);
        Err(windows_core::Error::from_hresult(windows_core::HRESULT(
            -2147467263,
        )))
    }
}

impl IUIAnimationInterpolator_Impl for AnimationContractMock_Impl {
    fn SetInitialValueAndVelocity(
        &self,
        initialvalue: f64,
        initialvelocity: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDuration(&self, duration: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetFinalValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn InterpolateValue(&self, offset: f64) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn InterpolateVelocity(&self, offset: f64) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetDependencies(
        &self,
        initialvaluedependencies: *mut UI_ANIMATION_DEPENDENCIES,
        initialvelocitydependencies: *mut UI_ANIMATION_DEPENDENCIES,
        durationdependencies: *mut UI_ANIMATION_DEPENDENCIES,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationInterpolator2_Impl for AnimationContractMock_Impl {
    fn GetDimension(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInitialValueAndVelocity(
        &self,
        initialvalue: *const f64,
        initialvelocity: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDuration(&self, duration: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetFinalValue(&self, value: *mut f64, cdimension: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InterpolateValue(
        &self,
        offset: f64,
        value: *mut f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn InterpolateVelocity(
        &self,
        offset: f64,
        velocity: *mut f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPrimitiveInterpolation(
        &self,
        interpolation: windows_core::Ref<'_, IUIAnimationPrimitiveInterpolation>,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDependencies(
        &self,
        initialvaluedependencies: *mut UI_ANIMATION_DEPENDENCIES,
        initialvelocitydependencies: *mut UI_ANIMATION_DEPENDENCIES,
        durationdependencies: *mut UI_ANIMATION_DEPENDENCIES,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationLoopIterationChangeHandler2_Impl for AnimationContractMock_Impl {
    fn OnLoopIterationChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        id: usize,
        newiterationcount: u32,
        olditerationcount: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationManager_Impl for AnimationContractMock_Impl {
    fn CreateAnimationVariable(
        &self,
        initialvalue: f64,
    ) -> windows_core::Result<IUIAnimationVariable> {
        self.not_implemented()
    }
    fn ScheduleTransition(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        transition: windows_core::Ref<'_, IUIAnimationTransition>,
        timenow: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStoryboard(&self) -> windows_core::Result<IUIAnimationStoryboard> {
        self.not_implemented()
    }
    fn FinishAllStoryboards(&self, completiondeadline: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonAllStoryboards(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(
        &self,
        timenow: f64,
        updateresult: *mut UI_ANIMATION_UPDATE_RESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVariableFromTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<IUIAnimationVariable> {
        self.not_implemented()
    }
    fn GetStoryboardFromTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<IUIAnimationStoryboard> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<UI_ANIMATION_MANAGER_STATUS> {
        self.not_implemented()
    }
    fn SetAnimationMode(&self, mode: UI_ANIMATION_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetManagerEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationManagerEventHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCancelPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTrimPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCompressPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConcludePriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultLongestAcceptableDelay(&self, delay: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationManager2_Impl for AnimationContractMock_Impl {
    fn CreateAnimationVectorVariable(
        &self,
        initialvalue: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<IUIAnimationVariable2> {
        self.not_implemented()
    }
    fn CreateAnimationVariable(
        &self,
        initialvalue: f64,
    ) -> windows_core::Result<IUIAnimationVariable2> {
        self.not_implemented()
    }
    fn ScheduleTransition(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        transition: windows_core::Ref<'_, IUIAnimationTransition2>,
        timenow: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn CreateStoryboard(&self) -> windows_core::Result<IUIAnimationStoryboard2> {
        self.not_implemented()
    }
    fn FinishAllStoryboards(&self, completiondeadline: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AbandonAllStoryboards(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Update(
        &self,
        timenow: f64,
        updateresult: *mut UI_ANIMATION_UPDATE_RESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVariableFromTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<IUIAnimationVariable2> {
        self.not_implemented()
    }
    fn GetStoryboardFromTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<IUIAnimationStoryboard2> {
        self.not_implemented()
    }
    fn EstimateNextEventTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<UI_ANIMATION_MANAGER_STATUS> {
        self.not_implemented()
    }
    fn SetAnimationMode(&self, mode: UI_ANIMATION_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Pause(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Resume(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetManagerEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationManagerEventHandler2>,
        fregisterfornextanimationevent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCancelPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTrimPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetCompressPriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetConcludePriorityComparison(
        &self,
        comparison: windows_core::Ref<'_, IUIAnimationPriorityComparison2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetDefaultLongestAcceptableDelay(&self, delay: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Shutdown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationManagerEventHandler_Impl for AnimationContractMock_Impl {
    fn OnManagerStatusChanged(
        &self,
        newstatus: UI_ANIMATION_MANAGER_STATUS,
        previousstatus: UI_ANIMATION_MANAGER_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationManagerEventHandler2_Impl for AnimationContractMock_Impl {
    fn OnManagerStatusChanged(
        &self,
        newstatus: UI_ANIMATION_MANAGER_STATUS,
        previousstatus: UI_ANIMATION_MANAGER_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationPrimitiveInterpolation_Impl for AnimationContractMock_Impl {
    fn AddCubic(
        &self,
        dimension: u32,
        beginoffset: f64,
        constantcoefficient: f32,
        linearcoefficient: f32,
        quadraticcoefficient: f32,
        cubiccoefficient: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddSinusoidal(
        &self,
        dimension: u32,
        beginoffset: f64,
        bias: f32,
        amplitude: f32,
        frequency: f32,
        phase: f32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationPriorityComparison_Impl for AnimationContractMock_Impl {
    fn HasPriority(
        &self,
        scheduledstoryboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
        newstoryboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
        priorityeffect: UI_ANIMATION_PRIORITY_EFFECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationPriorityComparison2_Impl for AnimationContractMock_Impl {
    fn HasPriority(
        &self,
        scheduledstoryboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        newstoryboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        priorityeffect: UI_ANIMATION_PRIORITY_EFFECT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationStoryboard_Impl for AnimationContractMock_Impl {
    fn AddTransition(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        transition: windows_core::Ref<'_, IUIAnimationTransition>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddKeyframeAtOffset(
        &self,
        existingkeyframe: UI_ANIMATION_KEYFRAME,
        offset: f64,
    ) -> windows_core::Result<UI_ANIMATION_KEYFRAME> {
        self.not_implemented()
    }
    fn AddKeyframeAfterTransition(
        &self,
        transition: windows_core::Ref<'_, IUIAnimationTransition>,
    ) -> windows_core::Result<UI_ANIMATION_KEYFRAME> {
        self.not_implemented()
    }
    fn AddTransitionAtKeyframe(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        transition: windows_core::Ref<'_, IUIAnimationTransition>,
        startkeyframe: UI_ANIMATION_KEYFRAME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTransitionBetweenKeyframes(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        transition: windows_core::Ref<'_, IUIAnimationTransition>,
        startkeyframe: UI_ANIMATION_KEYFRAME,
        endkeyframe: UI_ANIMATION_KEYFRAME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RepeatBetweenKeyframes(
        &self,
        startkeyframe: UI_ANIMATION_KEYFRAME,
        endkeyframe: UI_ANIMATION_KEYFRAME,
        repetitioncount: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HoldVariable(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLongestAcceptableDelay(&self, delay: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Schedule(
        &self,
        timenow: f64,
        schedulingresult: *mut UI_ANIMATION_SCHEDULING_RESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Conclude(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish(&self, completiondeadline: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abandon(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTag(
        &self,
        object: windows_core::OutRef<'_, windows_core::IUnknown>,
        id: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<UI_ANIMATION_STORYBOARD_STATUS> {
        self.not_implemented()
    }
    fn GetElapsedTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStoryboardEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationStoryboardEventHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationStoryboard2_Impl for AnimationContractMock_Impl {
    fn AddTransition(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        transition: windows_core::Ref<'_, IUIAnimationTransition2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddKeyframeAtOffset(
        &self,
        existingkeyframe: UI_ANIMATION_KEYFRAME,
        offset: f64,
    ) -> windows_core::Result<UI_ANIMATION_KEYFRAME> {
        self.not_implemented()
    }
    fn AddKeyframeAfterTransition(
        &self,
        transition: windows_core::Ref<'_, IUIAnimationTransition2>,
    ) -> windows_core::Result<UI_ANIMATION_KEYFRAME> {
        self.not_implemented()
    }
    fn AddTransitionAtKeyframe(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        transition: windows_core::Ref<'_, IUIAnimationTransition2>,
        startkeyframe: UI_ANIMATION_KEYFRAME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn AddTransitionBetweenKeyframes(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        transition: windows_core::Ref<'_, IUIAnimationTransition2>,
        startkeyframe: UI_ANIMATION_KEYFRAME,
        endkeyframe: UI_ANIMATION_KEYFRAME,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn RepeatBetweenKeyframes(
        &self,
        startkeyframe: UI_ANIMATION_KEYFRAME,
        endkeyframe: UI_ANIMATION_KEYFRAME,
        crepetition: f64,
        repeatmode: UI_ANIMATION_REPEAT_MODE,
        piterationchangehandler: windows_core::Ref<'_, IUIAnimationLoopIterationChangeHandler2>,
        id: usize,
        fregisterfornextanimationevent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn HoldVariable(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLongestAcceptableDelay(&self, delay: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetSkipDuration(&self, secondsduration: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Schedule(
        &self,
        timenow: f64,
        schedulingresult: *mut UI_ANIMATION_SCHEDULING_RESULT,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Conclude(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Finish(&self, completiondeadline: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Abandon(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTag(
        &self,
        object: windows_core::OutRef<'_, windows_core::IUnknown>,
        id: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetStatus(&self) -> windows_core::Result<UI_ANIMATION_STORYBOARD_STATUS> {
        self.not_implemented()
    }
    fn GetElapsedTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetStoryboardEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationStoryboardEventHandler2>,
        fregisterstatuschangefornextanimationevent: windows_core::BOOL,
        fregisterupdatefornextanimationevent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationStoryboardEventHandler_Impl for AnimationContractMock_Impl {
    fn OnStoryboardStatusChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
        newstatus: UI_ANIMATION_STORYBOARD_STATUS,
        previousstatus: UI_ANIMATION_STORYBOARD_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStoryboardUpdated(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationStoryboardEventHandler2_Impl for AnimationContractMock_Impl {
    fn OnStoryboardStatusChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        newstatus: UI_ANIMATION_STORYBOARD_STATUS,
        previousstatus: UI_ANIMATION_STORYBOARD_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnStoryboardUpdated(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationTimer_Impl for AnimationContractMock_Impl {
    fn SetTimerUpdateHandler(
        &self,
        updatehandler: windows_core::Ref<'_, IUIAnimationTimerUpdateHandler>,
        idlebehavior: UI_ANIMATION_IDLE_BEHAVIOR,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTimerEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationTimerEventHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Enable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn Disable(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsEnabled(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTime(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn SetFrameRateThreshold(&self, framespersecond: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationTimerClientEventHandler_Impl for AnimationContractMock_Impl {
    fn OnTimerClientStatusChanged(
        &self,
        newstatus: UI_ANIMATION_TIMER_CLIENT_STATUS,
        previousstatus: UI_ANIMATION_TIMER_CLIENT_STATUS,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationTimerEventHandler_Impl for AnimationContractMock_Impl {
    fn OnPreUpdate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnPostUpdate(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn OnRenderingTooSlow(&self, framespersecond: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationTimerUpdateHandler_Impl for AnimationContractMock_Impl {
    fn OnUpdate(&self, timenow: f64) -> windows_core::Result<UI_ANIMATION_UPDATE_RESULT> {
        self.not_implemented()
    }
    fn SetTimerClientEventHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationTimerClientEventHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn ClearTimerClientEventHandler(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationTransition_Impl for AnimationContractMock_Impl {
    fn SetInitialValue(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitialVelocity(&self, velocity: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDurationKnown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IUIAnimationTransition2_Impl for AnimationContractMock_Impl {
    fn GetDimension(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn SetInitialValue(&self, value: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitialVectorValue(
        &self,
        value: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitialVelocity(&self, velocity: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetInitialVectorVelocity(
        &self,
        velocity: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn IsDurationKnown(&self) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetDuration(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
}

impl IUIAnimationTransitionFactory_Impl for AnimationContractMock_Impl {
    fn CreateTransition(
        &self,
        interpolator: windows_core::Ref<'_, IUIAnimationInterpolator>,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
}

impl IUIAnimationTransitionFactory2_Impl for AnimationContractMock_Impl {
    fn CreateTransition(
        &self,
        interpolator: windows_core::Ref<'_, IUIAnimationInterpolator2>,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
}

impl IUIAnimationTransitionLibrary_Impl for AnimationContractMock_Impl {
    fn CreateInstantaneousTransition(
        &self,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateConstantTransition(
        &self,
        duration: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateDiscreteTransition(
        &self,
        delay: f64,
        finalvalue: f64,
        hold: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateLinearTransition(
        &self,
        duration: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateLinearTransitionFromSpeed(
        &self,
        speed: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateSinusoidalTransitionFromVelocity(
        &self,
        duration: f64,
        period: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateSinusoidalTransitionFromRange(
        &self,
        duration: f64,
        minimumvalue: f64,
        maximumvalue: f64,
        period: f64,
        slope: UI_ANIMATION_SLOPE,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateAccelerateDecelerateTransition(
        &self,
        duration: f64,
        finalvalue: f64,
        accelerationratio: f64,
        decelerationratio: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateReversalTransition(
        &self,
        duration: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateCubicTransition(
        &self,
        duration: f64,
        finalvalue: f64,
        finalvelocity: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateSmoothStopTransition(
        &self,
        maximumduration: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
    fn CreateParabolicTransitionFromAcceleration(
        &self,
        finalvalue: f64,
        finalvelocity: f64,
        acceleration: f64,
    ) -> windows_core::Result<IUIAnimationTransition> {
        self.not_implemented()
    }
}

impl IUIAnimationTransitionLibrary2_Impl for AnimationContractMock_Impl {
    fn CreateInstantaneousTransition(
        &self,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateInstantaneousVectorTransition(
        &self,
        finalvalue: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateConstantTransition(
        &self,
        duration: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateDiscreteTransition(
        &self,
        delay: f64,
        finalvalue: f64,
        hold: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateDiscreteVectorTransition(
        &self,
        delay: f64,
        finalvalue: *const f64,
        cdimension: u32,
        hold: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateLinearTransition(
        &self,
        duration: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateLinearVectorTransition(
        &self,
        duration: f64,
        finalvalue: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateLinearTransitionFromSpeed(
        &self,
        speed: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateLinearVectorTransitionFromSpeed(
        &self,
        speed: f64,
        finalvalue: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateSinusoidalTransitionFromVelocity(
        &self,
        duration: f64,
        period: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateSinusoidalTransitionFromRange(
        &self,
        duration: f64,
        minimumvalue: f64,
        maximumvalue: f64,
        period: f64,
        slope: UI_ANIMATION_SLOPE,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateAccelerateDecelerateTransition(
        &self,
        duration: f64,
        finalvalue: f64,
        accelerationratio: f64,
        decelerationratio: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateReversalTransition(
        &self,
        duration: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateCubicTransition(
        &self,
        duration: f64,
        finalvalue: f64,
        finalvelocity: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateCubicVectorTransition(
        &self,
        duration: f64,
        finalvalue: *const f64,
        finalvelocity: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateSmoothStopTransition(
        &self,
        maximumduration: f64,
        finalvalue: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateParabolicTransitionFromAcceleration(
        &self,
        finalvalue: f64,
        finalvelocity: f64,
        acceleration: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateCubicBezierLinearTransition(
        &self,
        duration: f64,
        finalvalue: f64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
    fn CreateCubicBezierLinearVectorTransition(
        &self,
        duration: f64,
        finalvalue: *const f64,
        cdimension: u32,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    ) -> windows_core::Result<IUIAnimationTransition2> {
        self.not_implemented()
    }
}

impl IUIAnimationVariable_Impl for AnimationContractMock_Impl {
    fn GetValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetFinalValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetPreviousValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFinalIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetPreviousIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetCurrentStoryboard(&self) -> windows_core::Result<IUIAnimationStoryboard> {
        self.not_implemented()
    }
    fn SetLowerBound(&self, bound: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUpperBound(&self, bound: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRoundingMode(&self, mode: UI_ANIMATION_ROUNDING_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTag(
        &self,
        object: windows_core::OutRef<'_, windows_core::IUnknown>,
        id: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVariableChangeHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationVariableChangeHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVariableIntegerChangeHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationVariableIntegerChangeHandler>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariable2_Impl for AnimationContractMock_Impl {
    fn GetDimension(&self) -> windows_core::Result<u32> {
        self.not_implemented()
    }
    fn GetValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetVectorValue(&self, value: *mut f64, cdimension: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurve(
        &self,
        animation: windows_core::Ref<
            '_,
            windows::Win32::Graphics::DirectComposition::IDCompositionAnimation,
        >,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetVectorCurve(
        &self,
        animation: *const Option<
            windows::Win32::Graphics::DirectComposition::IDCompositionAnimation,
        >,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFinalValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetFinalVectorValue(
        &self,
        finalvalue: *mut f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreviousValue(&self) -> windows_core::Result<f64> {
        self.not_implemented()
    }
    fn GetPreviousVectorValue(
        &self,
        previousvalue: *mut f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetIntegerVectorValue(&self, value: *mut i32, cdimension: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetFinalIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetFinalIntegerVectorValue(
        &self,
        finalvalue: *mut i32,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetPreviousIntegerValue(&self) -> windows_core::Result<i32> {
        self.not_implemented()
    }
    fn GetPreviousIntegerVectorValue(
        &self,
        previousvalue: *mut i32,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetCurrentStoryboard(&self) -> windows_core::Result<IUIAnimationStoryboard2> {
        self.not_implemented()
    }
    fn SetLowerBound(&self, bound: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetLowerBoundVector(&self, bound: *const f64, cdimension: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUpperBound(&self, bound: f64) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetUpperBoundVector(&self, bound: *const f64, cdimension: u32) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetRoundingMode(&self, mode: UI_ANIMATION_ROUNDING_MODE) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetTag(
        &self,
        object: windows_core::Ref<'_, windows_core::IUnknown>,
        id: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn GetTag(
        &self,
        object: windows_core::OutRef<'_, windows_core::IUnknown>,
        id: *mut u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVariableChangeHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationVariableChangeHandler2>,
        fregisterfornextanimationevent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVariableIntegerChangeHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationVariableIntegerChangeHandler2>,
        fregisterfornextanimationevent: windows_core::BOOL,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
    fn SetVariableCurveChangeHandler(
        &self,
        handler: windows_core::Ref<'_, IUIAnimationVariableCurveChangeHandler2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariableChangeHandler_Impl for AnimationContractMock_Impl {
    fn OnValueChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        newvalue: f64,
        previousvalue: f64,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariableChangeHandler2_Impl for AnimationContractMock_Impl {
    fn OnValueChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        newvalue: *const f64,
        previousvalue: *const f64,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariableCurveChangeHandler2_Impl for AnimationContractMock_Impl {
    fn OnCurveChanged(
        &self,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariableIntegerChangeHandler_Impl for AnimationContractMock_Impl {
    fn OnIntegerValueChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard>,
        variable: windows_core::Ref<'_, IUIAnimationVariable>,
        newvalue: i32,
        previousvalue: i32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

impl IUIAnimationVariableIntegerChangeHandler2_Impl for AnimationContractMock_Impl {
    fn OnIntegerValueChanged(
        &self,
        storyboard: windows_core::Ref<'_, IUIAnimationStoryboard2>,
        variable: windows_core::Ref<'_, IUIAnimationVariable2>,
        newvalue: *const i32,
        previousvalue: *const i32,
        cdimension: u32,
    ) -> windows_core::Result<()> {
        self.not_implemented()
    }
}

#[test]
fn ui_animation_com_contract_vtables_dispatch_all_methods() {
    let object = ComObject::new(AnimationContractMock::default());
    unsafe {
        {
            let interface = object.as_interface::<IUIAnimationInterpolator>();
            let _ = (interface.vtable().SetInitialValueAndVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().InterpolateValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InterpolateVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDependencies)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationInterpolator2>();
            let _ = (interface.vtable().GetDimension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialValueAndVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InterpolateValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().InterpolateVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPrimitiveInterpolation)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetDependencies)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationLoopIterationChangeHandler2>();
            let _ = (interface.vtable().OnLoopIterationChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationManager>();
            let _ = (interface.vtable().CreateAnimationVariable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ScheduleTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStoryboard)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FinishAllStoryboards)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbandonAllStoryboards)(interface.as_raw());
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVariableFromTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStoryboardFromTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnimationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ =
                (interface.vtable().SetManagerEventHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetCancelPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTrimPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCompressPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConcludePriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultLongestAcceptableDelay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAnimationManager2>();
            let _ = (interface.vtable().CreateAnimationVectorVariable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAnimationVariable)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().ScheduleTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateStoryboard)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().FinishAllStoryboards)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().AbandonAllStoryboards)(interface.as_raw());
            let _ = (interface.vtable().Update)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetVariableFromTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStoryboardFromTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().EstimateNextEventTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetAnimationMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Pause)(interface.as_raw());
            let _ = (interface.vtable().Resume)(interface.as_raw());
            let _ = (interface.vtable().SetManagerEventHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCancelPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTrimPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetCompressPriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetConcludePriorityComparison)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetDefaultLongestAcceptableDelay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Shutdown)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAnimationManagerEventHandler>();
            let _ = (interface.vtable().OnManagerStatusChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationManagerEventHandler2>();
            let _ = (interface.vtable().OnManagerStatusChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationPrimitiveInterpolation>();
            let _ = (interface.vtable().AddCubic)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddSinusoidal)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationPriorityComparison>();
            let _ = (interface.vtable().HasPriority)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationPriorityComparison2>();
            let _ = (interface.vtable().HasPriority)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationStoryboard>();
            let _ = (interface.vtable().AddTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddKeyframeAtOffset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddKeyframeAfterTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTransitionAtKeyframe)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTransitionBetweenKeyframes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RepeatBetweenKeyframes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HoldVariable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLongestAcceptableDelay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().Schedule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Conclude)(interface.as_raw());
            let _ = (interface.vtable().Finish)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abandon)(interface.as_raw());
            let _ = (interface.vtable().SetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStoryboardEventHandler)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationStoryboard2>();
            let _ = (interface.vtable().AddTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddKeyframeAtOffset)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddKeyframeAfterTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTransitionAtKeyframe)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().AddTransitionBetweenKeyframes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().RepeatBetweenKeyframes)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().HoldVariable)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLongestAcceptableDelay)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetSkipDuration)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Schedule)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().Conclude)(interface.as_raw());
            let _ = (interface.vtable().Finish)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Abandon)(interface.as_raw());
            let _ = (interface.vtable().SetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetStatus)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetElapsedTime)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetStoryboardEventHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationStoryboardEventHandler>();
            let _ = (interface.vtable().OnStoryboardStatusChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnStoryboardUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationStoryboardEventHandler2>();
            let _ = (interface.vtable().OnStoryboardStatusChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().OnStoryboardUpdated)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationTimer>();
            let _ = (interface.vtable().SetTimerUpdateHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().SetTimerEventHandler)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().Enable)(interface.as_raw());
            let _ = (interface.vtable().Disable)(interface.as_raw());
            let _ = (interface.vtable().IsEnabled)(interface.as_raw());
            let _ = (interface.vtable().GetTime)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().SetFrameRateThreshold)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationTimerClientEventHandler>();
            let _ = (interface.vtable().OnTimerClientStatusChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationTimerEventHandler>();
            let _ = (interface.vtable().OnPreUpdate)(interface.as_raw());
            let _ = (interface.vtable().OnPostUpdate)(interface.as_raw());
            let _ = (interface.vtable().OnRenderingTooSlow)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationTimerUpdateHandler>();
            let _ = (interface.vtable().OnUpdate)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetTimerClientEventHandler)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().ClearTimerClientEventHandler)(interface.as_raw());
        }
        {
            let interface = object.as_interface::<IUIAnimationTransition>();
            let _ = (interface.vtable().SetInitialValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().IsDurationKnown)(interface.as_raw());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationTransition2>();
            let _ = (interface.vtable().GetDimension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetInitialVelocity)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetInitialVectorVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().IsDurationKnown)(interface.as_raw());
            let _ = (interface.vtable().GetDuration)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationTransitionFactory>();
            let _ = (interface.vtable().CreateTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationTransitionFactory2>();
            let _ = (interface.vtable().CreateTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationTransitionLibrary>();
            let _ = (interface.vtable().CreateInstantaneousTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateConstantTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDiscreteTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearTransitionFromSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSinusoidalTransitionFromVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSinusoidalTransitionFromRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAccelerateDecelerateTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateReversalTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCubicTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSmoothStopTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateParabolicTransitionFromAcceleration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationTransitionLibrary2>();
            let _ = (interface.vtable().CreateInstantaneousTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateInstantaneousVectorTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateConstantTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDiscreteTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateDiscreteVectorTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearVectorTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearTransitionFromSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateLinearVectorTransitionFromSpeed)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSinusoidalTransitionFromVelocity)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSinusoidalTransitionFromRange)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateAccelerateDecelerateTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateReversalTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCubicTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCubicVectorTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateSmoothStopTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateParabolicTransitionFromAcceleration)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCubicBezierLinearTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().CreateCubicBezierLinearVectorTransition)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariable>();
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviousValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntegerValue)(interface.as_raw(), Default::default());
            let _ =
                (interface.vtable().GetFinalIntegerValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviousIntegerValue)(
                interface.as_raw(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetCurrentStoryboard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLowerBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpperBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetRoundingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVariableChangeHandler)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVariableIntegerChangeHandler)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariable2>();
            let _ = (interface.vtable().GetDimension)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetCurve)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetVectorCurve)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetFinalValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPreviousValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetPreviousVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetIntegerValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetIntegerVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetFinalIntegerValue)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().GetFinalIntegerVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPreviousIntegerValue)(
                interface.as_raw(),
                Default::default(),
            );
            let _ = (interface.vtable().GetPreviousIntegerVectorValue)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ =
                (interface.vtable().GetCurrentStoryboard)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLowerBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetLowerBoundVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetUpperBound)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetUpperBoundVector)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetRoundingMode)(interface.as_raw(), Default::default());
            let _ = (interface.vtable().SetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().GetTag)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVariableChangeHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVariableIntegerChangeHandler)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
            );
            let _ = (interface.vtable().SetVariableCurveChangeHandler)(
                interface.as_raw(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariableChangeHandler>();
            let _ = (interface.vtable().OnValueChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariableChangeHandler2>();
            let _ = (interface.vtable().OnValueChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariableCurveChangeHandler2>();
            let _ = (interface.vtable().OnCurveChanged)(interface.as_raw(), Default::default());
        }
        {
            let interface = object.as_interface::<IUIAnimationVariableIntegerChangeHandler>();
            let _ = (interface.vtable().OnIntegerValueChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
        {
            let interface = object.as_interface::<IUIAnimationVariableIntegerChangeHandler2>();
            let _ = (interface.vtable().OnIntegerValueChanged)(
                interface.as_raw(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            );
        }
    }
    assert_eq!(
        object.invocations.load(Ordering::Relaxed),
        205,
        "every cataloged Windows.Win32.UI.Animation COM method vtable slot was dispatched"
    );
}
