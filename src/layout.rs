//! What a game update can move, found again at start-up, and what it can
//! change, checked against the game's own reflection data.
//!
//! A game update relinks the exe: the SDK's fixed addresses (the object
//! array, `FName::AppendString`, ProcessEvent, GWorld) move even when the
//! code behind them is the same. Those are found by signature here. What the
//! jukebox reads at fixed offsets (fields of the game's objects, the
//! parameters of the game functions it calls, enum values) only changes if
//! the game's own code changed, and the game describes all of it at run time:
//! every field's offset, every function's parameter size, every enum's
//! values. Each is compared with what this jukebox was built against, and
//! the jukebox only runs if all of them match.

use std::ffi::c_void;
use std::mem::{align_of, offset_of, size_of};

use sdk::CoreUObject::{UEnum, UFunction, UStruct};
use sdk::basic::{FField, FProperty};
use sdk::rt::{self, EClassCastFlags, FName, UClassType};

/// The parts of the exe that are code, as (start, length).
fn code_sections(base: usize) -> Vec<(usize, usize)> {
    let read_u16 = |at: usize| unsafe { std::ptr::read_unaligned(at as *const u16) } as usize;
    let read_u32 = |at: usize| unsafe { std::ptr::read_unaligned(at as *const u32) } as usize;
    let nt = base + read_u32(base + 0x3C);
    let count = read_u16(nt + 0x06);
    let first = nt + 0x18 + read_u16(nt + 0x14);
    const EXECUTE: usize = 0x2000_0000;
    (0..count)
        .map(|i| first + i * 40)
        .filter(|&s| read_u32(s + 36) & EXECUTE != 0)
        .map(|s| (base + read_u32(s + 12), read_u32(s + 8)))
        .collect()
}

/// The first place in the exe's code that matches `pattern` (hex bytes,
/// `??` for any byte).
fn find(base: usize, pattern: &str) -> Option<usize> {
    let pattern: Vec<Option<u8>> = pattern.split(' ').map(|b| u8::from_str_radix(b, 16).ok()).collect();
    let first = pattern[0]?;
    for (start, len) in code_sections(base) {
        let code = unsafe { std::slice::from_raw_parts(start as *const u8, len) };
        let Some(last) = len.checked_sub(pattern.len()) else { continue };
        let mut i = 0;
        while i <= last {
            match code[i..=last].iter().position(|&b| b == first) {
                None => break,
                Some(at) => i += at,
            }
            if pattern.iter().zip(&code[i..]).all(|(p, b)| p.is_none_or(|p| p == *b)) {
                return Some(start + i);
            }
            i += 1;
        }
    }
    None
}

/// The address a RIP-relative operand points at: `disp_at` is where its
/// 32-bit displacement sits, `next` where the instruction ends.
fn rip_target(disp_at: usize, next: usize) -> usize {
    let disp = unsafe { std::ptr::read_unaligned(disp_at as *const i32) };
    next.wrapping_add_signed(disp as isize)
}

// The signatures, the same ones the ultrawide fix uses (it found them on
// both builds so far).

/// `FName::AppendString(FString&)`: its prologue, then CMP byte ptr [rip+X],0;
/// MOV RSI,RDX; MOV EBX,[RCX]; MOV RDI,RCX. One match.
const APPEND_STRING: &str = "48 89 5C 24 ?? 48 89 74 24 ?? 57 48 83 EC ?? 80 3D ?? ?? ?? ?? 00 48 8B F2 8B 19 48 8B F9 74 ??";
/// A chunk lookup into the object array: MOV RAX,[rip+Objects]; MOV
/// RCX,[RAX+RCX*8]; LEA RAX,[RCX+RDX*8]. About 300 copies, all of the same
/// table, so the first will do.
const OBJECT_CHUNKS: &str = "48 8B 05 ?? ?? ?? ?? 48 8B 0C C8 48 8D 04 D1";
/// `UObject::ProcessEvent` from its entry: the prologue, the object's flags
/// test and the function's native test (FunctionFlags at UFunction+0xB0).
const PROCESS_EVENT: &str = "40 55 56 57 41 54 41 55 41 56 41 57 48 81 EC ?? ?? ?? ?? 48 8D 6C 24 ?? 48 89 9D ?? ?? ?? ?? 48 8B 05 ?? ?? ?? ?? 48 33 C5 48 89 85 ?? ?? ?? ?? 8B 41 08 ?? 8B ?? C1 E8 1E ?? 8B ?? F6 D0 ?? 8B ?? A8 01 0F 84 ?? ?? ?? ?? 33 F6 F7 82 B0 00 00 00 00 04 00 00";

/// Points the SDK at the object array and `FName::AppendString` of this
/// build. Everything else the SDK does (names, class lookups, UFunction
/// calls) goes through these two.
pub fn resolve_sdk(base: usize) -> Result<(), String> {
    let append_string = find(base, APPEND_STRING).ok_or("FName::AppendString not found")?;
    let load = find(base, OBJECT_CHUNKS).ok_or("the object array not found")?;
    // The SDK addresses the array by its start; the chunk table sits at
    // GOBJECTS_OBJECTS within it.
    let objects = rip_target(load + 3, load + 7) - sdk::config::GOBJECTS_OBJECTS;
    FName::InitManually(append_string as *mut c_void);
    rt::GObjects.InitManually(objects as *mut c_void);
    log::info!(
        "layout: AppendString +{:X} (SDK +{:X}), objects +{:X} (SDK +{:X})",
        append_string - base,
        sdk::config::APPEND_STRING,
        objects - base,
        sdk::config::GOBJECTS
    );
    Ok(())
}

/// ProcessEvent, as the SDK reaches it: through slot `PROCESS_EVENT_INDEX`
/// of the Object class's virtual table. Checked against the signature, so a
/// changed table (a slot that now holds something else) is caught. When
/// the signature isn't found, another mod has hooked ProcessEvent's first
/// bytes; the slot is then taken as it is, and the caller checks the bytes
/// where it hooks. Returns the address and whether the signature vouched
/// for it. Waits up to 10 s for the Object class to be listed.
pub fn process_event(base: usize) -> Result<(usize, bool), String> {
    let index = sdk::config::PROCESS_EVENT_INDEX;
    let mut class = sdk::CoreUObject::UObject::static_class();
    for _ in 0..100 {
        if !class.is_null() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        class = sdk::CoreUObject::UObject::static_class();
    }
    if class.is_null() {
        return Err("the Object class never appeared".into());
    }
    let slot = unsafe { rt::GetVirtualFunction(class.cast(), index) } as usize;
    match find(base, PROCESS_EVENT) {
        Some(found) if found == slot => {
            log::info!("layout: ProcessEvent +{:X} (SDK +{:X}), in vtable slot {index:#X}", found - base, sdk::config::PROCESS_EVENT);
            Ok((found, true))
        }
        Some(found) => Err(format!("vtable slot {index:#X} holds +{:X}, ProcessEvent is at +{:X}", slot - base, found - base)),
        None => {
            log::info!("layout: ProcessEvent's signature not found (hooked by another mod?), vtable slot {index:#X} holds +{:X}", slot - base);
            Ok((slot, false))
        }
    }
}

/// Waits until the game has made its engine object, which it does only once
/// every module has loaded and described its classes, structs and enums.
/// Before that the classes are listed but still empty (no fields, no
/// functions) and the check would find none of it. On a slow start (a hard
/// drive, a busy PC) that is still the case when the game's window appears.
/// Returns how long it waited, or None if the engine didn't appear in time.
pub fn wait_for_engine(limit: std::time::Duration) -> Option<std::time::Duration> {
    let started = std::time::Instant::now();
    loop {
        if !sdk::Engine::UEngine::GetEngine().is_null() {
            return Some(started.elapsed());
        }
        if started.elapsed() >= limit {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// The current world, by way of the engine's game viewport. (The SDK's
/// `UWorld::GetWorld` reads GWorld at the dump's fixed address, which moves
/// with every update.) Null until the game has a viewport and a world.
pub fn world() -> *mut sdk::Engine::UWorld {
    let engine = sdk::Engine::UEngine::GetEngine();
    let Some(engine) = (unsafe { engine.as_ref() }) else { return std::ptr::null_mut() };
    unsafe { engine.GameViewport.as_ref() }.map_or(std::ptr::null_mut(), |v| v.World)
}

// --- The check ---

/// Where a field's owner is described.
enum Owner {
    Class(fn() -> *mut sdk::CoreUObject::UClass),
    Struct(&'static str),
}

/// A field the jukebox reads at a fixed offset.
struct Field {
    owner: Owner,
    owner_name: &'static str,
    name: &'static str,
    offset: usize,
}

/// A struct the jukebox copies or hands to the game whole.
struct Size {
    name: &'static str,
    size: usize,
    align: usize,
}

/// A game function the jukebox calls, with the size of the parameter block
/// it passes.
struct Func {
    class: fn() -> *mut sdk::CoreUObject::UClass,
    class_name: &'static str,
    name: &'static str,
    size: usize,
    align: usize,
}

/// An enum whose values the jukebox compares with or passes.
struct Enum {
    name: &'static str,
    values: &'static [(&'static str, u8)],
}

macro_rules! class_field {
    ($ty:ty, $name:literal, $field:ident) => {
        Field {
            owner: Owner::Class(<$ty as UClassType>::static_class),
            owner_name: $name,
            name: stringify!($field),
            offset: offset_of!($ty, $field),
        }
    };
}

macro_rules! struct_field {
    ($ty:ty, $name:literal, $field:ident) => {
        Field { owner: Owner::Struct($name), owner_name: $name, name: stringify!($field), offset: offset_of!($ty, $field) }
    };
}

macro_rules! size {
    ($ty:ty, $name:literal) => {
        Size { name: $name, size: size_of::<$ty>(), align: align_of::<$ty>() }
    };
}

macro_rules! func {
    ($class:ty, $name:literal, $func:literal, $params:ty) => {
        Func {
            class: <$class as UClassType>::static_class,
            class_name: $name,
            name: $func,
            size: size_of::<$params>(),
            align: align_of::<$params>(),
        }
    };
}

fn fields() -> Vec<Field> {
    use sdk::CriWareRuntime::{FAtomCueInfo, UManaMovie, UManaPlayer};
    use sdk::Engine::{UEngine, UGameViewportClient};
    use sdk::mucha::{FMAP_DATA, FPLAY_SOUND_PARAMETER, FTalkEventData, FTalkEventSequenceData, UCPP_Sound, UCPP_SoundManager, UCPP_UI_BattleSubsystem};
    vec![
        class_field!(UCPP_SoundManager, "CPP_SoundManager", m_pSoundAtomCueSheetMap),
        class_field!(UCPP_SoundManager, "CPP_SoundManager", m_pParmanentSoundAtomCueSheetMap),
        class_field!(UCPP_SoundManager, "CPP_SoundManager", m_PlaySoundList),
        class_field!(UCPP_Sound, "CPP_Sound", m_AtomComponent),
        class_field!(UCPP_UI_BattleSubsystem, "CPP_UI_BattleSubsystem", bDuringBattle),
        class_field!(UManaPlayer, "ManaPlayer", ManaMovie),
        class_field!(UManaMovie, "ManaMovie", AudioTracks),
        class_field!(UEngine, "Engine", GameViewport),
        class_field!(UGameViewportClient, "GameViewportClient", World),
        struct_field!(FTalkEventData, "TalkEventData", Category),
        struct_field!(FTalkEventData, "TalkEventData", Description),
        struct_field!(FTalkEventData, "TalkEventData", EventType),
        struct_field!(FTalkEventSequenceData, "TalkEventSequenceData", Name),
        struct_field!(FMAP_DATA, "MAP_DATA", ID),
        struct_field!(FMAP_DATA, "MAP_DATA", MapType),
        struct_field!(FMAP_DATA, "MAP_DATA", developmentName),
        struct_field!(FAtomCueInfo, "AtomCueInfo", Name),
        struct_field!(FAtomCueInfo, "AtomCueInfo", Duration),
        struct_field!(FAtomCueInfo, "AtomCueInfo", CategoryNames),
        struct_field!(FAtomCueInfo, "AtomCueInfo", AisacControlNames),
        struct_field!(FPLAY_SOUND_PARAMETER, "PLAY_SOUND_PARAMETER", startTime),
        struct_field!(FPLAY_SOUND_PARAMETER, "PLAY_SOUND_PARAMETER", isPersistAcrossLevelTransition),
    ]
}

fn sizes() -> Vec<Size> {
    use sdk::CriWareRuntime::FAtomCueInfo;
    use sdk::mucha::{FMAP_DATA, FPLAY_SOUND_PARAMETER, FTalkEventData, FTalkEventSequenceData};
    vec![
        size!(FTalkEventData, "TalkEventData"),
        size!(FTalkEventSequenceData, "TalkEventSequenceData"),
        size!(FMAP_DATA, "MAP_DATA"),
        size!(FAtomCueInfo, "AtomCueInfo"),
        size!(FPLAY_SOUND_PARAMETER, "PLAY_SOUND_PARAMETER"),
    ]
}

fn funcs() -> Vec<Func> {
    use sdk::CriWareRuntime::{UAtomComponent, UManaPlayer, USoundAtomCueSheet, params as cri};
    use sdk::Engine::{USubsystemBlueprintLibrary, params as engine};
    use sdk::UMG::{UWidget, params as umg};
    use sdk::mucha::{UCPP_BFL_Battle, UCPP_BFL_Map, UCPP_BFL_TalkEvent, UCPP_SoundManager, params as m};
    vec![
        func!(UWidget, "Widget", "HasKeyboardFocus", umg::Widget_HasKeyboardFocus),
        func!(UManaPlayer, "ManaPlayer", "IsPlaying", cri::ManaPlayer_IsPlaying),
        func!(USoundAtomCueSheet, "SoundAtomCueSheet", "GetNumCues", cri::SoundAtomCueSheet_GetNumCues),
        func!(USoundAtomCueSheet, "SoundAtomCueSheet", "BP_GetCueInfoFromIndex", cri::SoundAtomCueSheet_BP_GetCueInfoFromIndex),
        func!(UAtomComponent, "AtomComponent", "GetCueName", cri::AtomComponent_GetCueName),
        func!(USubsystemBlueprintLibrary, "SubsystemBlueprintLibrary", "GetWorldSubsystem", engine::SubsystemBlueprintLibrary_GetWorldSubsystem),
        func!(UCPP_BFL_TalkEvent, "CPP_BFL_TalkEvent", "GetCurrentEventId", m::CPP_BFL_TalkEvent_GetCurrentEventId),
        func!(UCPP_BFL_TalkEvent, "CPP_BFL_TalkEvent", "GetCurrentEventData", m::CPP_BFL_TalkEvent_GetCurrentEventData),
        func!(UCPP_BFL_TalkEvent, "CPP_BFL_TalkEvent", "GetCurrentSequenceData", m::CPP_BFL_TalkEvent_GetCurrentSequenceData),
        func!(UCPP_BFL_TalkEvent, "CPP_BFL_TalkEvent", "IsPlayingEvent", m::CPP_BFL_TalkEvent_IsPlayingEvent),
        func!(UCPP_BFL_Battle, "CPP_BFL_Battle", "IsBossBattle", m::CPP_BFL_Battle_IsBossBattle),
        func!(UCPP_BFL_Map, "CPP_BFL_Map", "GetCurrentMapId", m::CPP_BFL_Map_GetCurrentMapId),
        func!(UCPP_BFL_Map, "CPP_BFL_Map", "GetCurrntMapData", m::CPP_BFL_Map_GetCurrntMapData),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetCueSheetNameBGM", m::CPP_SoundManager_GetCueSheetNameBGM),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetDuration", m::CPP_SoundManager_GetDuration),
        func!(UCPP_SoundManager, "CPP_SoundManager", "FadeOutSound", m::CPP_SoundManager_FadeOutSound),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetFirstWaveDuration", m::CPP_SoundManager_GetFirstWaveDuration),
        func!(UCPP_SoundManager, "CPP_SoundManager", "PlaySound2D", m::CPP_SoundManager_PlaySound2D),
        func!(UCPP_SoundManager, "CPP_SoundManager", "IsExistPlaySound", m::CPP_SoundManager_IsExistPlaySound),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetTime", m::CPP_SoundManager_GetTime),
        func!(UCPP_SoundManager, "CPP_SoundManager", "SetVolume", m::CPP_SoundManager_SetVolume),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetVolume", m::CPP_SoundManager_GetVolume),
        func!(UCPP_SoundManager, "CPP_SoundManager", "PauseSound", m::CPP_SoundManager_PauseSound),
        func!(UCPP_SoundManager, "CPP_SoundManager", "ResumeSound", m::CPP_SoundManager_ResumeSound),
        func!(UCPP_SoundManager, "CPP_SoundManager", "StopSound", m::CPP_SoundManager_StopSound),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetSoundTotalVolumeForCategory", m::CPP_SoundManager_GetSoundTotalVolumeForCategory),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetSoundVolumeForCategory", m::CPP_SoundManager_GetSoundVolumeForCategory),
        func!(UCPP_SoundManager, "CPP_SoundManager", "GetCurrentPlayBGMId", m::CPP_SoundManager_GetCurrentPlayBGMId),
    ]
}

fn enums() -> Vec<Enum> {
    use sdk::mucha::{EeMapType, EeSoundCategory, EeSoundVolumeType};
    vec![
        Enum { name: "eMapType", values: EeMapType::__VARIANTS },
        Enum { name: "eSoundCategory", values: EeSoundCategory::__VARIANTS },
        Enum { name: "eSoundVolumeType", values: EeSoundVolumeType::__VARIANTS },
    ]
}

/// The offset of the property `name` declared on `owner` or one of its
/// supers, as the game describes it.
fn property_offset(owner: *const UStruct, name: &str) -> Option<usize> {
    let mut s = owner;
    while let Some(st) = unsafe { s.as_ref() } {
        let mut field: *const FField = st.ChildProperties;
        while let Some(f) = unsafe { field.as_ref() } {
            if f.Name.ToString() == name {
                return Some(unsafe { (*field.cast::<FProperty>()).Offset } as usize);
            }
            field = f.Next;
        }
        s = st.SuperStruct;
    }
    None
}

/// A struct's size as the game describes it, rounded up to `align` the way
/// a Rust struct's is (the game doesn't pad a parameter block's end).
fn described_size(s: *const UStruct, align: usize) -> usize {
    let size = unsafe { (*s).Size } as usize;
    size.div_ceil(align) * align
}

/// Finds the script structs and enums named in the check, by their names.
fn find_types(structs: &[&str], enums: &[&str]) -> std::collections::HashMap<String, *mut sdk::CoreUObject::UObject> {
    let mut found = std::collections::HashMap::new();
    for obj in rt::GObjects.iter() {
        let o = unsafe { &*obj };
        let want: &[&str] = if o.HasTypeFlag(EClassCastFlags::ScriptStruct) {
            structs
        } else if o.HasTypeFlag(EClassCastFlags::Enum) {
            enums
        } else {
            continue;
        };
        let name = o.GetName();
        if want.contains(&name.as_str()) {
            found.entry(name).or_insert(obj);
        }
    }
    found
}

/// Compares everything the jukebox relies on with the game's description of
/// it. Returns what differs; empty means all of it matches.
pub fn check() -> Vec<String> {
    let started = std::time::Instant::now();
    let fields = fields();
    let sizes = sizes();
    let funcs = funcs();
    let enums = enums();
    let mut struct_names: Vec<&str> = sizes.iter().map(|s| s.name).collect();
    struct_names.extend(fields.iter().filter_map(|f| match f.owner {
        Owner::Struct(name) => Some(name),
        Owner::Class(_) => None,
    }));
    let enum_names: Vec<&str> = enums.iter().map(|e| e.name).collect();
    let types = find_types(&struct_names, &enum_names);
    let mut wrong = Vec::new();

    for f in &fields {
        let owner: *const UStruct = match f.owner {
            Owner::Class(class) => class().cast(),
            Owner::Struct(name) => types.get(name).map_or(std::ptr::null(), |&o| o.cast()),
        };
        if owner.is_null() {
            wrong.push(format!("{} not found", f.owner_name));
            continue;
        }
        match property_offset(owner, f.name) {
            Some(at) if at == f.offset => {}
            Some(at) => wrong.push(format!("{}.{} is at {at:#X}, expected {:#X}", f.owner_name, f.name, f.offset)),
            None => wrong.push(format!("{}.{} not found", f.owner_name, f.name)),
        }
    }
    for s in &sizes {
        match types.get(s.name) {
            Some(&o) => {
                let size = described_size(o.cast(), s.align);
                if size != s.size {
                    wrong.push(format!("{} is {size:#X} bytes, expected {:#X}", s.name, s.size));
                }
            }
            None => wrong.push(format!("{} not found", s.name)),
        }
    }
    for f in &funcs {
        let class = (f.class)();
        let func: *mut UFunction = unsafe { class.as_ref() }.map_or(std::ptr::null_mut(), |c| c.GetFunction(f.class_name, f.name));
        if func.is_null() {
            wrong.push(format!("{}::{} not found", f.class_name, f.name));
            continue;
        }
        let size = described_size(func.cast(), f.align);
        if size != f.size {
            wrong.push(format!("{}::{} takes {size:#X} bytes of parameters, expected {:#X}", f.class_name, f.name, f.size));
        }
    }
    for e in &enums {
        let Some(&o) = types.get(e.name) else {
            wrong.push(format!("enum {} not found", e.name));
            continue;
        };
        let names = unsafe { &(*o.cast::<UEnum>()).Names };
        for &(variant, value) in e.values {
            // The game's names are "eMapType::Town"; the SDK's are "Town".
            let actual = names.as_slice().iter().find(|pair| {
                let n = pair.Key.ToString();
                n.rsplit("::").next() == Some(variant)
            });
            match actual {
                Some(pair) if pair.Value == value as i64 => {}
                Some(pair) => wrong.push(format!("{}::{variant} is {}, expected {value}", e.name, pair.Value)),
                None => wrong.push(format!("{}::{variant} not found", e.name)),
            }
        }
    }
    let total = fields.len() + sizes.len() + funcs.len() + enums.iter().map(|e| e.values.len()).sum::<usize>();
    log::info!(
        "layout: checked {total} fields, sizes, functions and enum values against the game in {} ms, {} differ",
        started.elapsed().as_millis(),
        wrong.len()
    );
    wrong
}
