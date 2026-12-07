//! Auto-generated catalog of all AnimateIcons (Lucide & Huge).

#[cfg(feature = "lucide")]
pub mod lucide;
#[cfg(feature = "huge")]
pub mod huge;

use crate::svg::IconDef;

/// Source icon library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Library {
    /// Lucide icon set (999 icons, `stroke-width = 2.0`).
    Lucide,
    /// HugeIcons set (501 icons, `stroke-width = 1.5`).
    Huge,
}

impl Library {
    /// Short human-readable label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lucide => "Lucide",
            Self::Huge => "Huge",
        }
    }
}

/// Every animated icon available in the enabled feature set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Icon {
    #[cfg(feature = "lucide")]
    LuAArrowDown,
    #[cfg(feature = "lucide")]
    LuAArrowUp,
    #[cfg(feature = "lucide")]
    LuAccessibility,
    #[cfg(feature = "lucide")]
    LuActivity,
    #[cfg(feature = "lucide")]
    LuAlarmClock,
    #[cfg(feature = "lucide")]
    LuAlarmClockCheck,
    #[cfg(feature = "lucide")]
    LuAlarmClockMinus,
    #[cfg(feature = "lucide")]
    LuAlarmClockOff,
    #[cfg(feature = "lucide")]
    LuAlarmClockPlus,
    #[cfg(feature = "lucide")]
    LuAlignCenter,
    #[cfg(feature = "lucide")]
    LuAlignJustify,
    #[cfg(feature = "lucide")]
    LuAlignLeft,
    #[cfg(feature = "lucide")]
    LuAlignRight,
    #[cfg(feature = "lucide")]
    LuAnchor,
    #[cfg(feature = "lucide")]
    LuAngry,
    #[cfg(feature = "lucide")]
    LuAnnoyed,
    #[cfg(feature = "lucide")]
    LuAppWindow,
    #[cfg(feature = "lucide")]
    LuArchive,
    #[cfg(feature = "lucide")]
    LuArrowBigDown,
    #[cfg(feature = "lucide")]
    LuArrowBigDownDash,
    #[cfg(feature = "lucide")]
    LuArrowBigLeft,
    #[cfg(feature = "lucide")]
    LuArrowBigLeftDash,
    #[cfg(feature = "lucide")]
    LuArrowBigRight,
    #[cfg(feature = "lucide")]
    LuArrowBigRightDash,
    #[cfg(feature = "lucide")]
    LuArrowBigUp,
    #[cfg(feature = "lucide")]
    LuArrowBigUpDash,
    #[cfg(feature = "lucide")]
    LuArrowDown,
    #[cfg(feature = "lucide")]
    LuArrowDown01,
    #[cfg(feature = "lucide")]
    LuArrowDown10,
    #[cfg(feature = "lucide")]
    LuArrowDownAZ,
    #[cfg(feature = "lucide")]
    LuArrowDownFromLine,
    #[cfg(feature = "lucide")]
    LuArrowDownLeft,
    #[cfg(feature = "lucide")]
    LuArrowDownNarrowWide,
    #[cfg(feature = "lucide")]
    LuArrowDownRight,
    #[cfg(feature = "lucide")]
    LuArrowDownToDot,
    #[cfg(feature = "lucide")]
    LuArrowDownToLine,
    #[cfg(feature = "lucide")]
    LuArrowDownUp,
    #[cfg(feature = "lucide")]
    LuArrowDownWideNarrow,
    #[cfg(feature = "lucide")]
    LuArrowDownZA,
    #[cfg(feature = "lucide")]
    LuArrowLeft,
    #[cfg(feature = "lucide")]
    LuArrowLeftFromLine,
    #[cfg(feature = "lucide")]
    LuArrowLeftRight,
    #[cfg(feature = "lucide")]
    LuArrowLeftToLine,
    #[cfg(feature = "lucide")]
    LuArrowRight,
    #[cfg(feature = "lucide")]
    LuArrowRightFromLine,
    #[cfg(feature = "lucide")]
    LuArrowRightLeft,
    #[cfg(feature = "lucide")]
    LuArrowRightToLine,
    #[cfg(feature = "lucide")]
    LuArrowUp,
    #[cfg(feature = "lucide")]
    LuArrowUp01,
    #[cfg(feature = "lucide")]
    LuArrowUp10,
    #[cfg(feature = "lucide")]
    LuArrowUpAZ,
    #[cfg(feature = "lucide")]
    LuArrowUpDown,
    #[cfg(feature = "lucide")]
    LuArrowUpFromDot,
    #[cfg(feature = "lucide")]
    LuArrowUpFromLine,
    #[cfg(feature = "lucide")]
    LuArrowUpLeft,
    #[cfg(feature = "lucide")]
    LuArrowUpNarrowWide,
    #[cfg(feature = "lucide")]
    LuArrowUpRight,
    #[cfg(feature = "lucide")]
    LuArrowUpToLine,
    #[cfg(feature = "lucide")]
    LuArrowUpWideNarrow,
    #[cfg(feature = "lucide")]
    LuArrowUpZA,
    #[cfg(feature = "lucide")]
    LuAtSign,
    #[cfg(feature = "lucide")]
    LuAtom,
    #[cfg(feature = "lucide")]
    LuAudioLines,
    #[cfg(feature = "lucide")]
    LuAudioLinesOff,
    #[cfg(feature = "lucide")]
    LuAudioLinesX,
    #[cfg(feature = "lucide")]
    LuAudioWaveform,
    #[cfg(feature = "lucide")]
    LuBadgeCent,
    #[cfg(feature = "lucide")]
    LuBadgeCheck,
    #[cfg(feature = "lucide")]
    LuBadgeDollarSign,
    #[cfg(feature = "lucide")]
    LuBadgeInfo,
    #[cfg(feature = "lucide")]
    LuBadgePercent,
    #[cfg(feature = "lucide")]
    LuBaggageClaim,
    #[cfg(feature = "lucide")]
    LuBan,
    #[cfg(feature = "lucide")]
    LuBanknote,
    #[cfg(feature = "lucide")]
    LuBanknoteArrowDown,
    #[cfg(feature = "lucide")]
    LuBanknoteArrowUp,
    #[cfg(feature = "lucide")]
    LuBanknoteCheck,
    #[cfg(feature = "lucide")]
    LuBanknoteX,
    #[cfg(feature = "lucide")]
    LuBarcode,
    #[cfg(feature = "lucide")]
    LuBattery,
    #[cfg(feature = "lucide")]
    LuBatteryCharging,
    #[cfg(feature = "lucide")]
    LuBatteryFull,
    #[cfg(feature = "lucide")]
    LuBatteryLow,
    #[cfg(feature = "lucide")]
    LuBatteryMedium,
    #[cfg(feature = "lucide")]
    LuBatteryPlus,
    #[cfg(feature = "lucide")]
    LuBatteryWarning,
    #[cfg(feature = "lucide")]
    LuBell,
    #[cfg(feature = "lucide")]
    LuBellDot,
    #[cfg(feature = "lucide")]
    LuBellElectric,
    #[cfg(feature = "lucide")]
    LuBellMinus,
    #[cfg(feature = "lucide")]
    LuBellOff,
    #[cfg(feature = "lucide")]
    LuBellPlus,
    #[cfg(feature = "lucide")]
    LuBellRing,
    #[cfg(feature = "lucide")]
    LuBicepsFlexed,
    #[cfg(feature = "lucide")]
    LuBike,
    #[cfg(feature = "lucide")]
    LuBitcoin,
    #[cfg(feature = "lucide")]
    LuBlend,
    #[cfg(feature = "lucide")]
    LuBlocks,
    #[cfg(feature = "lucide")]
    LuBluetooth,
    #[cfg(feature = "lucide")]
    LuBold,
    #[cfg(feature = "lucide")]
    LuBolt,
    #[cfg(feature = "lucide")]
    LuBookOpen,
    #[cfg(feature = "lucide")]
    LuBookOpenCheck,
    #[cfg(feature = "lucide")]
    LuBookOpenText,
    #[cfg(feature = "lucide")]
    LuBookmark,
    #[cfg(feature = "lucide")]
    LuBookmarkCheck,
    #[cfg(feature = "lucide")]
    LuBookmarkMinus,
    #[cfg(feature = "lucide")]
    LuBookmarkOff,
    #[cfg(feature = "lucide")]
    LuBookmarkPlus,
    #[cfg(feature = "lucide")]
    LuBookmarkX,
    #[cfg(feature = "lucide")]
    LuBot,
    #[cfg(feature = "lucide")]
    LuBox,
    #[cfg(feature = "lucide")]
    LuBoxes,
    #[cfg(feature = "lucide")]
    LuBrain,
    #[cfg(feature = "lucide")]
    LuBriefcase,
    #[cfg(feature = "lucide")]
    LuBringToFront,
    #[cfg(feature = "lucide")]
    LuBug,
    #[cfg(feature = "lucide")]
    LuBugOff,
    #[cfg(feature = "lucide")]
    LuBugPlay,
    #[cfg(feature = "lucide")]
    LuBuilding,
    #[cfg(feature = "lucide")]
    LuBuilding2,
    #[cfg(feature = "lucide")]
    LuBuildingComplex,
    #[cfg(feature = "lucide")]
    LuBuildingComplexPlus,
    #[cfg(feature = "lucide")]
    LuCalculator,
    #[cfg(feature = "lucide")]
    LuCalendar,
    #[cfg(feature = "lucide")]
    LuCalendarArrowDown,
    #[cfg(feature = "lucide")]
    LuCalendarArrowUp,
    #[cfg(feature = "lucide")]
    LuCalendarCheck,
    #[cfg(feature = "lucide")]
    LuCalendarChevronsRight,
    #[cfg(feature = "lucide")]
    LuCalendarClock,
    #[cfg(feature = "lucide")]
    LuCalendarCog,
    #[cfg(feature = "lucide")]
    LuCalendarDays,
    #[cfg(feature = "lucide")]
    LuCalendarFold,
    #[cfg(feature = "lucide")]
    LuCalendarHeart,
    #[cfg(feature = "lucide")]
    LuCalendarMinus,
    #[cfg(feature = "lucide")]
    LuCalendarOff,
    #[cfg(feature = "lucide")]
    LuCalendarPlus,
    #[cfg(feature = "lucide")]
    LuCalendarRange,
    #[cfg(feature = "lucide")]
    LuCalendarSearch,
    #[cfg(feature = "lucide")]
    LuCalendarSync,
    #[cfg(feature = "lucide")]
    LuCalendarX,
    #[cfg(feature = "lucide")]
    LuCalendars,
    #[cfg(feature = "lucide")]
    LuCamera,
    #[cfg(feature = "lucide")]
    LuCameraOff,
    #[cfg(feature = "lucide")]
    LuCaptions,
    #[cfg(feature = "lucide")]
    LuCar,
    #[cfg(feature = "lucide")]
    LuCaseLower,
    #[cfg(feature = "lucide")]
    LuCaseSensitive,
    #[cfg(feature = "lucide")]
    LuCaseUpper,
    #[cfg(feature = "lucide")]
    LuCast,
    #[cfg(feature = "lucide")]
    LuCat,
    #[cfg(feature = "lucide")]
    LuCctv,
    #[cfg(feature = "lucide")]
    LuCctvOff,
    #[cfg(feature = "lucide")]
    LuChartArea,
    #[cfg(feature = "lucide")]
    LuChartBar,
    #[cfg(feature = "lucide")]
    LuChartBarBig,
    #[cfg(feature = "lucide")]
    LuChartBarDecreasing,
    #[cfg(feature = "lucide")]
    LuChartBarIncreasing,
    #[cfg(feature = "lucide")]
    LuChartCandlestick,
    #[cfg(feature = "lucide")]
    LuChartColumn,
    #[cfg(feature = "lucide")]
    LuChartColumnBig,
    #[cfg(feature = "lucide")]
    LuChartColumnDecreasing,
    #[cfg(feature = "lucide")]
    LuChartColumnIncreasing,
    #[cfg(feature = "lucide")]
    LuChartGantt,
    #[cfg(feature = "lucide")]
    LuChartLine,
    #[cfg(feature = "lucide")]
    LuChartNetwork,
    #[cfg(feature = "lucide")]
    LuChartNoAxesColumn,
    #[cfg(feature = "lucide")]
    LuChartNoAxesCombined,
    #[cfg(feature = "lucide")]
    LuChartPie,
    #[cfg(feature = "lucide")]
    LuChartScatter,
    #[cfg(feature = "lucide")]
    LuChartSpline,
    #[cfg(feature = "lucide")]
    LuCheck,
    #[cfg(feature = "lucide")]
    LuCheckCheck,
    #[cfg(feature = "lucide")]
    LuChevronDown,
    #[cfg(feature = "lucide")]
    LuChevronFirst,
    #[cfg(feature = "lucide")]
    LuChevronLast,
    #[cfg(feature = "lucide")]
    LuChevronLeft,
    #[cfg(feature = "lucide")]
    LuChevronRight,
    #[cfg(feature = "lucide")]
    LuChevronUp,
    #[cfg(feature = "lucide")]
    LuChevronsDown,
    #[cfg(feature = "lucide")]
    LuChevronsDownUp,
    #[cfg(feature = "lucide")]
    LuChevronsLeft,
    #[cfg(feature = "lucide")]
    LuChevronsLeftRight,
    #[cfg(feature = "lucide")]
    LuChevronsLeftRightEllipsis,
    #[cfg(feature = "lucide")]
    LuChevronsRight,
    #[cfg(feature = "lucide")]
    LuChevronsRightLeft,
    #[cfg(feature = "lucide")]
    LuChevronsUp,
    #[cfg(feature = "lucide")]
    LuChevronsUpDown,
    #[cfg(feature = "lucide")]
    LuChrome,
    #[cfg(feature = "lucide")]
    LuCircle,
    #[cfg(feature = "lucide")]
    LuCircleAlert,
    #[cfg(feature = "lucide")]
    LuCircleArrowDown,
    #[cfg(feature = "lucide")]
    LuCircleArrowLeft,
    #[cfg(feature = "lucide")]
    LuCircleArrowOutDownLeft,
    #[cfg(feature = "lucide")]
    LuCircleArrowOutDownRight,
    #[cfg(feature = "lucide")]
    LuCircleArrowOutUpLeft,
    #[cfg(feature = "lucide")]
    LuCircleArrowOutUpRight,
    #[cfg(feature = "lucide")]
    LuCircleArrowRight,
    #[cfg(feature = "lucide")]
    LuCircleArrowUp,
    #[cfg(feature = "lucide")]
    LuCircleCheck,
    #[cfg(feature = "lucide")]
    LuCircleCheckBig,
    #[cfg(feature = "lucide")]
    LuCircleChevronDown,
    #[cfg(feature = "lucide")]
    LuCircleChevronLeft,
    #[cfg(feature = "lucide")]
    LuCircleChevronRight,
    #[cfg(feature = "lucide")]
    LuCircleChevronUp,
    #[cfg(feature = "lucide")]
    LuCircleDashed,
    #[cfg(feature = "lucide")]
    LuCircleDollarSign,
    #[cfg(feature = "lucide")]
    LuCircleDot,
    #[cfg(feature = "lucide")]
    LuCircleEllipsis,
    #[cfg(feature = "lucide")]
    LuCircleEuro,
    #[cfg(feature = "lucide")]
    LuCircleMinus,
    #[cfg(feature = "lucide")]
    LuCircleOff,
    #[cfg(feature = "lucide")]
    LuCirclePause,
    #[cfg(feature = "lucide")]
    LuCirclePercent,
    #[cfg(feature = "lucide")]
    LuCirclePlay,
    #[cfg(feature = "lucide")]
    LuCirclePlus,
    #[cfg(feature = "lucide")]
    LuCirclePoundSterling,
    #[cfg(feature = "lucide")]
    LuCirclePower,
    #[cfg(feature = "lucide")]
    LuCircleQuestionMark,
    #[cfg(feature = "lucide")]
    LuCircleSlash,
    #[cfg(feature = "lucide")]
    LuCircleSlash2,
    #[cfg(feature = "lucide")]
    LuCircleStar,
    #[cfg(feature = "lucide")]
    LuCircleStop,
    #[cfg(feature = "lucide")]
    LuCircleUser,
    #[cfg(feature = "lucide")]
    LuCircleUserRound,
    #[cfg(feature = "lucide")]
    LuCircleX,
    #[cfg(feature = "lucide")]
    LuClapperboard,
    #[cfg(feature = "lucide")]
    LuClipboard,
    #[cfg(feature = "lucide")]
    LuClipboardCheck,
    #[cfg(feature = "lucide")]
    LuClipboardClock,
    #[cfg(feature = "lucide")]
    LuClipboardList,
    #[cfg(feature = "lucide")]
    LuClipboardPaste,
    #[cfg(feature = "lucide")]
    LuClock,
    #[cfg(feature = "lucide")]
    LuClockAlert,
    #[cfg(feature = "lucide")]
    LuClockArrowDown,
    #[cfg(feature = "lucide")]
    LuClockArrowLeft,
    #[cfg(feature = "lucide")]
    LuClockArrowRight,
    #[cfg(feature = "lucide")]
    LuClockArrowUp,
    #[cfg(feature = "lucide")]
    LuClockCheck,
    #[cfg(feature = "lucide")]
    LuClockFading,
    #[cfg(feature = "lucide")]
    LuClockPlus,
    #[cfg(feature = "lucide")]
    LuCloud,
    #[cfg(feature = "lucide")]
    LuCloudCheck,
    #[cfg(feature = "lucide")]
    LuCloudDownload,
    #[cfg(feature = "lucide")]
    LuCloudDrizzle,
    #[cfg(feature = "lucide")]
    LuCloudFog,
    #[cfg(feature = "lucide")]
    LuCloudHail,
    #[cfg(feature = "lucide")]
    LuCloudLightning,
    #[cfg(feature = "lucide")]
    LuCloudMoon,
    #[cfg(feature = "lucide")]
    LuCloudMoonRain,
    #[cfg(feature = "lucide")]
    LuCloudOff,
    #[cfg(feature = "lucide")]
    LuCloudRain,
    #[cfg(feature = "lucide")]
    LuCloudRainWind,
    #[cfg(feature = "lucide")]
    LuCloudSnow,
    #[cfg(feature = "lucide")]
    LuCloudSun,
    #[cfg(feature = "lucide")]
    LuCloudSunRain,
    #[cfg(feature = "lucide")]
    LuCloudSync,
    #[cfg(feature = "lucide")]
    LuCloudUpload,
    #[cfg(feature = "lucide")]
    LuCloudy,
    #[cfg(feature = "lucide")]
    LuCode,
    #[cfg(feature = "lucide")]
    LuCodeXml,
    #[cfg(feature = "lucide")]
    LuCoffee,
    #[cfg(feature = "lucide")]
    LuCoins,
    #[cfg(feature = "lucide")]
    LuColumns2,
    #[cfg(feature = "lucide")]
    LuColumns3,
    #[cfg(feature = "lucide")]
    LuColumns4,
    #[cfg(feature = "lucide")]
    LuCommand,
    #[cfg(feature = "lucide")]
    LuCompass,
    #[cfg(feature = "lucide")]
    LuComponent,
    #[cfg(feature = "lucide")]
    LuContact,
    #[cfg(feature = "lucide")]
    LuContactRound,
    #[cfg(feature = "lucide")]
    LuContrast,
    #[cfg(feature = "lucide")]
    LuCookie,
    #[cfg(feature = "lucide")]
    LuCopy,
    #[cfg(feature = "lucide")]
    LuCopyCheck,
    #[cfg(feature = "lucide")]
    LuCopyPlus,
    #[cfg(feature = "lucide")]
    LuCornerDownLeft,
    #[cfg(feature = "lucide")]
    LuCornerDownRight,
    #[cfg(feature = "lucide")]
    LuCornerLeftDown,
    #[cfg(feature = "lucide")]
    LuCornerLeftUp,
    #[cfg(feature = "lucide")]
    LuCornerRightDown,
    #[cfg(feature = "lucide")]
    LuCornerRightUp,
    #[cfg(feature = "lucide")]
    LuCornerUpLeft,
    #[cfg(feature = "lucide")]
    LuCornerUpRight,
    #[cfg(feature = "lucide")]
    LuCpu,
    #[cfg(feature = "lucide")]
    LuCreditCard,
    #[cfg(feature = "lucide")]
    LuCreditCardCheck,
    #[cfg(feature = "lucide")]
    LuCreditCardMinus,
    #[cfg(feature = "lucide")]
    LuCreditCardPlus,
    #[cfg(feature = "lucide")]
    LuCreditCardReader,
    #[cfg(feature = "lucide")]
    LuCreditCardX,
    #[cfg(feature = "lucide")]
    LuCrop,
    #[cfg(feature = "lucide")]
    LuCrown,
    #[cfg(feature = "lucide")]
    LuDatabase,
    #[cfg(feature = "lucide")]
    LuDatabaseArrowDown,
    #[cfg(feature = "lucide")]
    LuDatabaseArrowUp,
    #[cfg(feature = "lucide")]
    LuDatabaseBackup,
    #[cfg(feature = "lucide")]
    LuDatabaseCheck,
    #[cfg(feature = "lucide")]
    LuDatabaseMinus,
    #[cfg(feature = "lucide")]
    LuDatabasePlus,
    #[cfg(feature = "lucide")]
    LuDatabaseSearch,
    #[cfg(feature = "lucide")]
    LuDatabaseX,
    #[cfg(feature = "lucide")]
    LuDatabaseZap,
    #[cfg(feature = "lucide")]
    LuDelete,
    #[cfg(feature = "lucide")]
    LuDiamond,
    #[cfg(feature = "lucide")]
    LuDiamondMinus,
    #[cfg(feature = "lucide")]
    LuDiamondPercent,
    #[cfg(feature = "lucide")]
    LuDiamondPlus,
    #[cfg(feature = "lucide")]
    LuDice5,
    #[cfg(feature = "lucide")]
    LuDiff,
    #[cfg(feature = "lucide")]
    LuDisc,
    #[cfg(feature = "lucide")]
    LuDisc2,
    #[cfg(feature = "lucide")]
    LuDisc3,
    #[cfg(feature = "lucide")]
    LuDiscAlbum,
    #[cfg(feature = "lucide")]
    LuDog,
    #[cfg(feature = "lucide")]
    LuDollarSign,
    #[cfg(feature = "lucide")]
    LuDoorOpen,
    #[cfg(feature = "lucide")]
    LuDownload,
    #[cfg(feature = "lucide")]
    LuDroplet,
    #[cfg(feature = "lucide")]
    LuDroplets,
    #[cfg(feature = "lucide")]
    LuDrum,
    #[cfg(feature = "lucide")]
    LuDumbbell,
    #[cfg(feature = "lucide")]
    LuEllipsis,
    #[cfg(feature = "lucide")]
    LuEllipsisVertical,
    #[cfg(feature = "lucide")]
    LuEraser,
    #[cfg(feature = "lucide")]
    LuEuro,
    #[cfg(feature = "lucide")]
    LuExpand,
    #[cfg(feature = "lucide")]
    LuExternalLink,
    #[cfg(feature = "lucide")]
    LuEye,
    #[cfg(feature = "lucide")]
    LuEyeClosed,
    #[cfg(feature = "lucide")]
    LuEyeOff,
    #[cfg(feature = "lucide")]
    LuFacebook,
    #[cfg(feature = "lucide")]
    LuFactory,
    #[cfg(feature = "lucide")]
    LuFastForward,
    #[cfg(feature = "lucide")]
    LuFeather,
    #[cfg(feature = "lucide")]
    LuFigma,
    #[cfg(feature = "lucide")]
    LuFile,
    #[cfg(feature = "lucide")]
    LuFileArchive,
    #[cfg(feature = "lucide")]
    LuFileCheck,
    #[cfg(feature = "lucide")]
    LuFileClock,
    #[cfg(feature = "lucide")]
    LuFileCode,
    #[cfg(feature = "lucide")]
    LuFileDown,
    #[cfg(feature = "lucide")]
    LuFileHeart,
    #[cfg(feature = "lucide")]
    LuFileImage,
    #[cfg(feature = "lucide")]
    LuFileKey,
    #[cfg(feature = "lucide")]
    LuFileLock,
    #[cfg(feature = "lucide")]
    LuFileMinus,
    #[cfg(feature = "lucide")]
    LuFileMusic,
    #[cfg(feature = "lucide")]
    LuFilePen,
    #[cfg(feature = "lucide")]
    LuFilePlus,
    #[cfg(feature = "lucide")]
    LuFileScan,
    #[cfg(feature = "lucide")]
    LuFileSearch,
    #[cfg(feature = "lucide")]
    LuFileSpreadsheet,
    #[cfg(feature = "lucide")]
    LuFileTerminal,
    #[cfg(feature = "lucide")]
    LuFileText,
    #[cfg(feature = "lucide")]
    LuFileType,
    #[cfg(feature = "lucide")]
    LuFileUp,
    #[cfg(feature = "lucide")]
    LuFileX,
    #[cfg(feature = "lucide")]
    LuFiles,
    #[cfg(feature = "lucide")]
    LuFilm,
    #[cfg(feature = "lucide")]
    LuFilter,
    #[cfg(feature = "lucide")]
    LuFingerprintPattern,
    #[cfg(feature = "lucide")]
    LuFish,
    #[cfg(feature = "lucide")]
    LuFlag,
    #[cfg(feature = "lucide")]
    LuFlagOff,
    #[cfg(feature = "lucide")]
    LuFlagTriangleRight,
    #[cfg(feature = "lucide")]
    LuFlame,
    #[cfg(feature = "lucide")]
    LuFlaskConical,
    #[cfg(feature = "lucide")]
    LuFoldVertical,
    #[cfg(feature = "lucide")]
    LuFolder,
    #[cfg(feature = "lucide")]
    LuFolderCheck,
    #[cfg(feature = "lucide")]
    LuFolderClosed,
    #[cfg(feature = "lucide")]
    LuFolderDot,
    #[cfg(feature = "lucide")]
    LuFolderHeart,
    #[cfg(feature = "lucide")]
    LuFolderKey,
    #[cfg(feature = "lucide")]
    LuFolderLock,
    #[cfg(feature = "lucide")]
    LuFolderMinus,
    #[cfg(feature = "lucide")]
    LuFolderOpen,
    #[cfg(feature = "lucide")]
    LuFolderPlus,
    #[cfg(feature = "lucide")]
    LuFolderSearch,
    #[cfg(feature = "lucide")]
    LuFolderTree,
    #[cfg(feature = "lucide")]
    LuFolderX,
    #[cfg(feature = "lucide")]
    LuFootprints,
    #[cfg(feature = "lucide")]
    LuFramer,
    #[cfg(feature = "lucide")]
    LuFullscreen,
    #[cfg(feature = "lucide")]
    LuFunnelX,
    #[cfg(feature = "lucide")]
    LuGalleryHorizontal,
    #[cfg(feature = "lucide")]
    LuGamepad,
    #[cfg(feature = "lucide")]
    LuGauge,
    #[cfg(feature = "lucide")]
    LuGem,
    #[cfg(feature = "lucide")]
    LuGeorgianLari,
    #[cfg(feature = "lucide")]
    LuGhost,
    #[cfg(feature = "lucide")]
    LuGift,
    #[cfg(feature = "lucide")]
    LuGitBranch,
    #[cfg(feature = "lucide")]
    LuGitBranchMinus,
    #[cfg(feature = "lucide")]
    LuGitBranchPlus,
    #[cfg(feature = "lucide")]
    LuGitCommitHorizontal,
    #[cfg(feature = "lucide")]
    LuGitCommitVertical,
    #[cfg(feature = "lucide")]
    LuGitCompare,
    #[cfg(feature = "lucide")]
    LuGitCompareArrows,
    #[cfg(feature = "lucide")]
    LuGitFork,
    #[cfg(feature = "lucide")]
    LuGitGraph,
    #[cfg(feature = "lucide")]
    LuGitMerge,
    #[cfg(feature = "lucide")]
    LuGitMergeConflict,
    #[cfg(feature = "lucide")]
    LuGitPullRequest,
    #[cfg(feature = "lucide")]
    LuGitPullRequestArrow,
    #[cfg(feature = "lucide")]
    LuGitPullRequestClosed,
    #[cfg(feature = "lucide")]
    LuGitPullRequestCreate,
    #[cfg(feature = "lucide")]
    LuGitPullRequestCreateArrow,
    #[cfg(feature = "lucide")]
    LuGitPullRequestDraft,
    #[cfg(feature = "lucide")]
    LuGithub,
    #[cfg(feature = "lucide")]
    LuGitlab,
    #[cfg(feature = "lucide")]
    LuGlobe,
    #[cfg(feature = "lucide")]
    LuGlobeLock,
    #[cfg(feature = "lucide")]
    LuGraduationCap,
    #[cfg(feature = "lucide")]
    LuGrid2x2,
    #[cfg(feature = "lucide")]
    LuGrid2x2Check,
    #[cfg(feature = "lucide")]
    LuGrid2x2Plus,
    #[cfg(feature = "lucide")]
    LuGrid2x2X,
    #[cfg(feature = "lucide")]
    LuGrid3x2,
    #[cfg(feature = "lucide")]
    LuGrid3x3,
    #[cfg(feature = "lucide")]
    LuGripVertical,
    #[cfg(feature = "lucide")]
    LuGuitar,
    #[cfg(feature = "lucide")]
    LuHammer,
    #[cfg(feature = "lucide")]
    LuHand,
    #[cfg(feature = "lucide")]
    LuHandCoins,
    #[cfg(feature = "lucide")]
    LuHandHeart,
    #[cfg(feature = "lucide")]
    LuHandshake,
    #[cfg(feature = "lucide")]
    LuHardDrive,
    #[cfg(feature = "lucide")]
    LuHardDriveDownload,
    #[cfg(feature = "lucide")]
    LuHardDriveUpload,
    #[cfg(feature = "lucide")]
    LuHash,
    #[cfg(feature = "lucide")]
    LuHaze,
    #[cfg(feature = "lucide")]
    LuHeading,
    #[cfg(feature = "lucide")]
    LuHeading1,
    #[cfg(feature = "lucide")]
    LuHeading2,
    #[cfg(feature = "lucide")]
    LuHeading3,
    #[cfg(feature = "lucide")]
    LuHeading4,
    #[cfg(feature = "lucide")]
    LuHeading5,
    #[cfg(feature = "lucide")]
    LuHeading6,
    #[cfg(feature = "lucide")]
    LuHeadphoneOff,
    #[cfg(feature = "lucide")]
    LuHeadphones,
    #[cfg(feature = "lucide")]
    LuHeadset,
    #[cfg(feature = "lucide")]
    LuHeart,
    #[cfg(feature = "lucide")]
    LuHeartCrack,
    #[cfg(feature = "lucide")]
    LuHeartHandshake,
    #[cfg(feature = "lucide")]
    LuHeartMinus,
    #[cfg(feature = "lucide")]
    LuHeartOff,
    #[cfg(feature = "lucide")]
    LuHeartPlus,
    #[cfg(feature = "lucide")]
    LuHeartPulse,
    #[cfg(feature = "lucide")]
    LuHeartX,
    #[cfg(feature = "lucide")]
    LuHexagon,
    #[cfg(feature = "lucide")]
    LuHighlighter,
    #[cfg(feature = "lucide")]
    LuHistory,
    #[cfg(feature = "lucide")]
    LuHospital,
    #[cfg(feature = "lucide")]
    LuHotel,
    #[cfg(feature = "lucide")]
    LuHourglass,
    #[cfg(feature = "lucide")]
    LuHouse,
    #[cfg(feature = "lucide")]
    LuHouseCog,
    #[cfg(feature = "lucide")]
    LuHouseHeart,
    #[cfg(feature = "lucide")]
    LuHousePlug,
    #[cfg(feature = "lucide")]
    LuHousePlus,
    #[cfg(feature = "lucide")]
    LuHouseWifi,
    #[cfg(feature = "lucide")]
    LuImage,
    #[cfg(feature = "lucide")]
    LuImageOff,
    #[cfg(feature = "lucide")]
    LuImagePlus,
    #[cfg(feature = "lucide")]
    LuInbox,
    #[cfg(feature = "lucide")]
    LuIndentDecrease,
    #[cfg(feature = "lucide")]
    LuIndentIncrease,
    #[cfg(feature = "lucide")]
    LuIndianRupee,
    #[cfg(feature = "lucide")]
    LuInfinity,
    #[cfg(feature = "lucide")]
    LuInfo,
    #[cfg(feature = "lucide")]
    LuInstagram,
    #[cfg(feature = "lucide")]
    LuItalic,
    #[cfg(feature = "lucide")]
    LuJapaneseYen,
    #[cfg(feature = "lucide")]
    LuKanban,
    #[cfg(feature = "lucide")]
    LuKey,
    #[cfg(feature = "lucide")]
    LuKeyRound,
    #[cfg(feature = "lucide")]
    LuKeySquare,
    #[cfg(feature = "lucide")]
    LuKeyboard,
    #[cfg(feature = "lucide")]
    LuLandmark,
    #[cfg(feature = "lucide")]
    LuLanguages,
    #[cfg(feature = "lucide")]
    LuLaptop,
    #[cfg(feature = "lucide")]
    LuLaptopMinimal,
    #[cfg(feature = "lucide")]
    LuLaptopMinimalCheck,
    #[cfg(feature = "lucide")]
    LuLayers,
    #[cfg(feature = "lucide")]
    LuLayoutDashboard,
    #[cfg(feature = "lucide")]
    LuLayoutGrid,
    #[cfg(feature = "lucide")]
    LuLayoutList,
    #[cfg(feature = "lucide")]
    LuLayoutPanelLeft,
    #[cfg(feature = "lucide")]
    LuLayoutPanelTop,
    #[cfg(feature = "lucide")]
    LuLayoutTemplate,
    #[cfg(feature = "lucide")]
    LuLeaf,
    #[cfg(feature = "lucide")]
    LuLifeBuoy,
    #[cfg(feature = "lucide")]
    LuLightbulb,
    #[cfg(feature = "lucide")]
    LuLink,
    #[cfg(feature = "lucide")]
    LuLinkedin,
    #[cfg(feature = "lucide")]
    LuList,
    #[cfg(feature = "lucide")]
    LuListCheck,
    #[cfg(feature = "lucide")]
    LuListChecks,
    #[cfg(feature = "lucide")]
    LuListChevronsDownUp,
    #[cfg(feature = "lucide")]
    LuListChevronsUpDown,
    #[cfg(feature = "lucide")]
    LuListCollapse,
    #[cfg(feature = "lucide")]
    LuListEnd,
    #[cfg(feature = "lucide")]
    LuListFilter,
    #[cfg(feature = "lucide")]
    LuListFilterPlus,
    #[cfg(feature = "lucide")]
    LuListMinus,
    #[cfg(feature = "lucide")]
    LuListOrdered,
    #[cfg(feature = "lucide")]
    LuListPlus,
    #[cfg(feature = "lucide")]
    LuListStart,
    #[cfg(feature = "lucide")]
    LuListTodo,
    #[cfg(feature = "lucide")]
    LuListTree,
    #[cfg(feature = "lucide")]
    LuListX,
    #[cfg(feature = "lucide")]
    LuLoader,
    #[cfg(feature = "lucide")]
    LuLoaderCircle,
    #[cfg(feature = "lucide")]
    LuLocate,
    #[cfg(feature = "lucide")]
    LuLocateFixed,
    #[cfg(feature = "lucide")]
    LuLocateOff,
    #[cfg(feature = "lucide")]
    LuLock,
    #[cfg(feature = "lucide")]
    LuLockKeyhole,
    #[cfg(feature = "lucide")]
    LuLockKeyholeOpen,
    #[cfg(feature = "lucide")]
    LuLockOpen,
    #[cfg(feature = "lucide")]
    LuLogIn,
    #[cfg(feature = "lucide")]
    LuLogOut,
    #[cfg(feature = "lucide")]
    LuMagnet,
    #[cfg(feature = "lucide")]
    LuMail,
    #[cfg(feature = "lucide")]
    LuMailCheck,
    #[cfg(feature = "lucide")]
    LuMailClock,
    #[cfg(feature = "lucide")]
    LuMailMinus,
    #[cfg(feature = "lucide")]
    LuMailOpen,
    #[cfg(feature = "lucide")]
    LuMailPlus,
    #[cfg(feature = "lucide")]
    LuMailSearch,
    #[cfg(feature = "lucide")]
    LuMailWarning,
    #[cfg(feature = "lucide")]
    LuMailX,
    #[cfg(feature = "lucide")]
    LuMailbox,
    #[cfg(feature = "lucide")]
    LuMails,
    #[cfg(feature = "lucide")]
    LuMap,
    #[cfg(feature = "lucide")]
    LuMapMinus,
    #[cfg(feature = "lucide")]
    LuMapPin,
    #[cfg(feature = "lucide")]
    LuMapPinCheck,
    #[cfg(feature = "lucide")]
    LuMapPinCheckInside,
    #[cfg(feature = "lucide")]
    LuMapPinHouse,
    #[cfg(feature = "lucide")]
    LuMapPinMinus,
    #[cfg(feature = "lucide")]
    LuMapPinMinusInside,
    #[cfg(feature = "lucide")]
    LuMapPinOff,
    #[cfg(feature = "lucide")]
    LuMapPinPen,
    #[cfg(feature = "lucide")]
    LuMapPinPlus,
    #[cfg(feature = "lucide")]
    LuMapPinPlusInside,
    #[cfg(feature = "lucide")]
    LuMapPinSearch,
    #[cfg(feature = "lucide")]
    LuMapPinX,
    #[cfg(feature = "lucide")]
    LuMapPinXInside,
    #[cfg(feature = "lucide")]
    LuMapPinned,
    #[cfg(feature = "lucide")]
    LuMapPlus,
    #[cfg(feature = "lucide")]
    LuMars,
    #[cfg(feature = "lucide")]
    LuMaximize,
    #[cfg(feature = "lucide")]
    LuMaximize2,
    #[cfg(feature = "lucide")]
    LuMedal,
    #[cfg(feature = "lucide")]
    LuMegaphone,
    #[cfg(feature = "lucide")]
    LuMemoryStick,
    #[cfg(feature = "lucide")]
    LuMenu,
    #[cfg(feature = "lucide")]
    LuMessageCircle,
    #[cfg(feature = "lucide")]
    LuMessageCircleCheck,
    #[cfg(feature = "lucide")]
    LuMessageCircleCode,
    #[cfg(feature = "lucide")]
    LuMessageCircleDashed,
    #[cfg(feature = "lucide")]
    LuMessageCircleDashedCheck,
    #[cfg(feature = "lucide")]
    LuMessageCircleHeart,
    #[cfg(feature = "lucide")]
    LuMessageCircleMore,
    #[cfg(feature = "lucide")]
    LuMessageCircleOff,
    #[cfg(feature = "lucide")]
    LuMessageCirclePlus,
    #[cfg(feature = "lucide")]
    LuMessageCircleQuestionMark,
    #[cfg(feature = "lucide")]
    LuMessageCircleReply,
    #[cfg(feature = "lucide")]
    LuMessageCircleWarning,
    #[cfg(feature = "lucide")]
    LuMessageCircleX,
    #[cfg(feature = "lucide")]
    LuMessageSquare,
    #[cfg(feature = "lucide")]
    LuMessageSquareCheck,
    #[cfg(feature = "lucide")]
    LuMessageSquareCode,
    #[cfg(feature = "lucide")]
    LuMessageSquareDashed,
    #[cfg(feature = "lucide")]
    LuMessageSquareDiff,
    #[cfg(feature = "lucide")]
    LuMessageSquareDot,
    #[cfg(feature = "lucide")]
    LuMessageSquareHeart,
    #[cfg(feature = "lucide")]
    LuMessageSquareLock,
    #[cfg(feature = "lucide")]
    LuMessageSquareMore,
    #[cfg(feature = "lucide")]
    LuMessageSquareOff,
    #[cfg(feature = "lucide")]
    LuMessageSquarePlus,
    #[cfg(feature = "lucide")]
    LuMessageSquareQuote,
    #[cfg(feature = "lucide")]
    LuMessageSquareReply,
    #[cfg(feature = "lucide")]
    LuMessageSquareShare,
    #[cfg(feature = "lucide")]
    LuMessageSquareText,
    #[cfg(feature = "lucide")]
    LuMessageSquareWarning,
    #[cfg(feature = "lucide")]
    LuMessageSquareX,
    #[cfg(feature = "lucide")]
    LuMessagesCircle,
    #[cfg(feature = "lucide")]
    LuMessagesSquare,
    #[cfg(feature = "lucide")]
    LuMic,
    #[cfg(feature = "lucide")]
    LuMicAudioLines,
    #[cfg(feature = "lucide")]
    LuMicOff,
    #[cfg(feature = "lucide")]
    LuMicSignal,
    #[cfg(feature = "lucide")]
    LuMicVocal,
    #[cfg(feature = "lucide")]
    LuMicrochip,
    #[cfg(feature = "lucide")]
    LuMilestone,
    #[cfg(feature = "lucide")]
    LuMinimize,
    #[cfg(feature = "lucide")]
    LuMinimize2,
    #[cfg(feature = "lucide")]
    LuMinus,
    #[cfg(feature = "lucide")]
    LuMonitor,
    #[cfg(feature = "lucide")]
    LuMonitorCheck,
    #[cfg(feature = "lucide")]
    LuMonitorCloud,
    #[cfg(feature = "lucide")]
    LuMonitorCog,
    #[cfg(feature = "lucide")]
    LuMonitorDot,
    #[cfg(feature = "lucide")]
    LuMonitorDown,
    #[cfg(feature = "lucide")]
    LuMonitorOff,
    #[cfg(feature = "lucide")]
    LuMonitorPause,
    #[cfg(feature = "lucide")]
    LuMonitorPc,
    #[cfg(feature = "lucide")]
    LuMonitorPlay,
    #[cfg(feature = "lucide")]
    LuMonitorSmartphone,
    #[cfg(feature = "lucide")]
    LuMonitorSpeaker,
    #[cfg(feature = "lucide")]
    LuMonitorStop,
    #[cfg(feature = "lucide")]
    LuMonitorUp,
    #[cfg(feature = "lucide")]
    LuMonitorX,
    #[cfg(feature = "lucide")]
    LuMoon,
    #[cfg(feature = "lucide")]
    LuMoonStar,
    #[cfg(feature = "lucide")]
    LuMountain,
    #[cfg(feature = "lucide")]
    LuMouse,
    #[cfg(feature = "lucide")]
    LuMousePointer,
    #[cfg(feature = "lucide")]
    LuMousePointerClick,
    #[cfg(feature = "lucide")]
    LuMove,
    #[cfg(feature = "lucide")]
    LuMoveDiagonal,
    #[cfg(feature = "lucide")]
    LuMoveDiagonal2,
    #[cfg(feature = "lucide")]
    LuMoveDown,
    #[cfg(feature = "lucide")]
    LuMoveDownLeft,
    #[cfg(feature = "lucide")]
    LuMoveDownRight,
    #[cfg(feature = "lucide")]
    LuMoveHorizontal,
    #[cfg(feature = "lucide")]
    LuMoveLeft,
    #[cfg(feature = "lucide")]
    LuMoveRight,
    #[cfg(feature = "lucide")]
    LuMoveUp,
    #[cfg(feature = "lucide")]
    LuMoveUpLeft,
    #[cfg(feature = "lucide")]
    LuMoveUpRight,
    #[cfg(feature = "lucide")]
    LuMoveVertical,
    #[cfg(feature = "lucide")]
    LuMusic,
    #[cfg(feature = "lucide")]
    LuMusic2,
    #[cfg(feature = "lucide")]
    LuMusic3,
    #[cfg(feature = "lucide")]
    LuMusic4,
    #[cfg(feature = "lucide")]
    LuNavigation,
    #[cfg(feature = "lucide")]
    LuNavigation2,
    #[cfg(feature = "lucide")]
    LuNetwork,
    #[cfg(feature = "lucide")]
    LuNfc,
    #[cfg(feature = "lucide")]
    LuNotebookPen,
    #[cfg(feature = "lucide")]
    LuOctagon,
    #[cfg(feature = "lucide")]
    LuOctagonAlert,
    #[cfg(feature = "lucide")]
    LuOctagonMinus,
    #[cfg(feature = "lucide")]
    LuOctagonPause,
    #[cfg(feature = "lucide")]
    LuOctagonX,
    #[cfg(feature = "lucide")]
    LuOrbit,
    #[cfg(feature = "lucide")]
    LuPackage,
    #[cfg(feature = "lucide")]
    LuPackageCheck,
    #[cfg(feature = "lucide")]
    LuPackageOpen,
    #[cfg(feature = "lucide")]
    LuPackagePlus,
    #[cfg(feature = "lucide")]
    LuPackageSearch,
    #[cfg(feature = "lucide")]
    LuPackageX,
    #[cfg(feature = "lucide")]
    LuPaintBucket,
    #[cfg(feature = "lucide")]
    LuPaintbrush,
    #[cfg(feature = "lucide")]
    LuPalette,
    #[cfg(feature = "lucide")]
    LuPanelBottom,
    #[cfg(feature = "lucide")]
    LuPanelBottomClose,
    #[cfg(feature = "lucide")]
    LuPanelBottomDashed,
    #[cfg(feature = "lucide")]
    LuPanelBottomOpen,
    #[cfg(feature = "lucide")]
    LuPanelLeft,
    #[cfg(feature = "lucide")]
    LuPanelLeftClose,
    #[cfg(feature = "lucide")]
    LuPanelLeftDashed,
    #[cfg(feature = "lucide")]
    LuPanelLeftOpen,
    #[cfg(feature = "lucide")]
    LuPanelLeftRightDashed,
    #[cfg(feature = "lucide")]
    LuPanelRight,
    #[cfg(feature = "lucide")]
    LuPanelRightClose,
    #[cfg(feature = "lucide")]
    LuPanelRightDashed,
    #[cfg(feature = "lucide")]
    LuPanelRightOpen,
    #[cfg(feature = "lucide")]
    LuPanelTop,
    #[cfg(feature = "lucide")]
    LuPanelTopBottomDashed,
    #[cfg(feature = "lucide")]
    LuPanelTopClose,
    #[cfg(feature = "lucide")]
    LuPanelTopDashed,
    #[cfg(feature = "lucide")]
    LuPanelTopOpen,
    #[cfg(feature = "lucide")]
    LuPaperclip,
    #[cfg(feature = "lucide")]
    LuPartyPopper,
    #[cfg(feature = "lucide")]
    LuPause,
    #[cfg(feature = "lucide")]
    LuPawPrint,
    #[cfg(feature = "lucide")]
    LuPenTool,
    #[cfg(feature = "lucide")]
    LuPencil,
    #[cfg(feature = "lucide")]
    LuPentagon,
    #[cfg(feature = "lucide")]
    LuPercent,
    #[cfg(feature = "lucide")]
    LuPhilippinePeso,
    #[cfg(feature = "lucide")]
    LuPhone,
    #[cfg(feature = "lucide")]
    LuPhoneCall,
    #[cfg(feature = "lucide")]
    LuPhoneForwarded,
    #[cfg(feature = "lucide")]
    LuPhoneIncoming,
    #[cfg(feature = "lucide")]
    LuPhoneMissed,
    #[cfg(feature = "lucide")]
    LuPhoneOff,
    #[cfg(feature = "lucide")]
    LuPiano,
    #[cfg(feature = "lucide")]
    LuPictureInPicture,
    #[cfg(feature = "lucide")]
    LuPiggyBank,
    #[cfg(feature = "lucide")]
    LuPilcrow,
    #[cfg(feature = "lucide")]
    LuPilcrowLeft,
    #[cfg(feature = "lucide")]
    LuPilcrowRight,
    #[cfg(feature = "lucide")]
    LuPill,
    #[cfg(feature = "lucide")]
    LuPin,
    #[cfg(feature = "lucide")]
    LuPinOff,
    #[cfg(feature = "lucide")]
    LuPipette,
    #[cfg(feature = "lucide")]
    LuPlane,
    #[cfg(feature = "lucide")]
    LuPlay,
    #[cfg(feature = "lucide")]
    LuPlayOff,
    #[cfg(feature = "lucide")]
    LuPlug,
    #[cfg(feature = "lucide")]
    LuPlug2,
    #[cfg(feature = "lucide")]
    LuPlugZap,
    #[cfg(feature = "lucide")]
    LuPlus,
    #[cfg(feature = "lucide")]
    LuPodcast,
    #[cfg(feature = "lucide")]
    LuPoundSterling,
    #[cfg(feature = "lucide")]
    LuPower,
    #[cfg(feature = "lucide")]
    LuPowerOff,
    #[cfg(feature = "lucide")]
    LuPresentation,
    #[cfg(feature = "lucide")]
    LuPrinter,
    #[cfg(feature = "lucide")]
    LuPuzzle,
    #[cfg(feature = "lucide")]
    LuQrCode,
    #[cfg(feature = "lucide")]
    LuQuote,
    #[cfg(feature = "lucide")]
    LuRabbit,
    #[cfg(feature = "lucide")]
    LuRadar,
    #[cfg(feature = "lucide")]
    LuRadio,
    #[cfg(feature = "lucide")]
    LuRadioOff,
    #[cfg(feature = "lucide")]
    LuRadioReceiver,
    #[cfg(feature = "lucide")]
    LuRainbow,
    #[cfg(feature = "lucide")]
    LuReceipt,
    #[cfg(feature = "lucide")]
    LuReceiptText,
    #[cfg(feature = "lucide")]
    LuRecycle,
    #[cfg(feature = "lucide")]
    LuRedo,
    #[cfg(feature = "lucide")]
    LuRefreshCcw,
    #[cfg(feature = "lucide")]
    LuRefreshCcwDot,
    #[cfg(feature = "lucide")]
    LuRefreshCw,
    #[cfg(feature = "lucide")]
    LuRefreshCwOff,
    #[cfg(feature = "lucide")]
    LuRegex,
    #[cfg(feature = "lucide")]
    LuRemoveFormatting,
    #[cfg(feature = "lucide")]
    LuRepeat,
    #[cfg(feature = "lucide")]
    LuRepeat1,
    #[cfg(feature = "lucide")]
    LuRepeat2,
    #[cfg(feature = "lucide")]
    LuReply,
    #[cfg(feature = "lucide")]
    LuReplyAll,
    #[cfg(feature = "lucide")]
    LuRewind,
    #[cfg(feature = "lucide")]
    LuRocket,
    #[cfg(feature = "lucide")]
    LuRotateCcw,
    #[cfg(feature = "lucide")]
    LuRotateCw,
    #[cfg(feature = "lucide")]
    LuRoute,
    #[cfg(feature = "lucide")]
    LuRouteOff,
    #[cfg(feature = "lucide")]
    LuRouter,
    #[cfg(feature = "lucide")]
    LuRows2,
    #[cfg(feature = "lucide")]
    LuRows3,
    #[cfg(feature = "lucide")]
    LuRows4,
    #[cfg(feature = "lucide")]
    LuRss,
    #[cfg(feature = "lucide")]
    LuRuler,
    #[cfg(feature = "lucide")]
    LuRussianRuble,
    #[cfg(feature = "lucide")]
    LuSaudiRiyal,
    #[cfg(feature = "lucide")]
    LuSave,
    #[cfg(feature = "lucide")]
    LuScan,
    #[cfg(feature = "lucide")]
    LuScanLine,
    #[cfg(feature = "lucide")]
    LuScanQrCode,
    #[cfg(feature = "lucide")]
    LuSchool,
    #[cfg(feature = "lucide")]
    LuScissors,
    #[cfg(feature = "lucide")]
    LuScreenShare,
    #[cfg(feature = "lucide")]
    LuScrollText,
    #[cfg(feature = "lucide")]
    LuSearch,
    #[cfg(feature = "lucide")]
    LuSearchX,
    #[cfg(feature = "lucide")]
    LuSend,
    #[cfg(feature = "lucide")]
    LuSendHorizontal,
    #[cfg(feature = "lucide")]
    LuServer,
    #[cfg(feature = "lucide")]
    LuServerCog,
    #[cfg(feature = "lucide")]
    LuServerCrash,
    #[cfg(feature = "lucide")]
    LuServerOff,
    #[cfg(feature = "lucide")]
    LuServerPlus,
    #[cfg(feature = "lucide")]
    LuSettings,
    #[cfg(feature = "lucide")]
    LuShapes,
    #[cfg(feature = "lucide")]
    LuShare,
    #[cfg(feature = "lucide")]
    LuShield,
    #[cfg(feature = "lucide")]
    LuShieldAlert,
    #[cfg(feature = "lucide")]
    LuShieldBan,
    #[cfg(feature = "lucide")]
    LuShieldCheck,
    #[cfg(feature = "lucide")]
    LuShieldCog,
    #[cfg(feature = "lucide")]
    LuShieldCogCorner,
    #[cfg(feature = "lucide")]
    LuShieldEllipsis,
    #[cfg(feature = "lucide")]
    LuShieldHalf,
    #[cfg(feature = "lucide")]
    LuShieldKeyhole,
    #[cfg(feature = "lucide")]
    LuShieldLock,
    #[cfg(feature = "lucide")]
    LuShieldMinus,
    #[cfg(feature = "lucide")]
    LuShieldOff,
    #[cfg(feature = "lucide")]
    LuShieldPlus,
    #[cfg(feature = "lucide")]
    LuShieldQuestionMark,
    #[cfg(feature = "lucide")]
    LuShieldUser,
    #[cfg(feature = "lucide")]
    LuShieldX,
    #[cfg(feature = "lucide")]
    LuShoppingBag,
    #[cfg(feature = "lucide")]
    LuShoppingBasket,
    #[cfg(feature = "lucide")]
    LuShoppingCart,
    #[cfg(feature = "lucide")]
    LuShoppingCartMinus,
    #[cfg(feature = "lucide")]
    LuShoppingCartPlus,
    #[cfg(feature = "lucide")]
    LuShrink,
    #[cfg(feature = "lucide")]
    LuShuffle,
    #[cfg(feature = "lucide")]
    LuSigma,
    #[cfg(feature = "lucide")]
    LuSignal,
    #[cfg(feature = "lucide")]
    LuSignalHigh,
    #[cfg(feature = "lucide")]
    LuSignalLow,
    #[cfg(feature = "lucide")]
    LuSignalMedium,
    #[cfg(feature = "lucide")]
    LuSignalZero,
    #[cfg(feature = "lucide")]
    LuSignature,
    #[cfg(feature = "lucide")]
    LuSignpost,
    #[cfg(feature = "lucide")]
    LuSignpostBig,
    #[cfg(feature = "lucide")]
    LuSiren,
    #[cfg(feature = "lucide")]
    LuSkipBack,
    #[cfg(feature = "lucide")]
    LuSkipForward,
    #[cfg(feature = "lucide")]
    LuSlidersHorizontal,
    #[cfg(feature = "lucide")]
    LuSmartphone,
    #[cfg(feature = "lucide")]
    LuSmartphoneCharging,
    #[cfg(feature = "lucide")]
    LuSmartphoneNfc,
    #[cfg(feature = "lucide")]
    LuSnowflake,
    #[cfg(feature = "lucide")]
    LuSparkles,
    #[cfg(feature = "lucide")]
    LuSpeaker,
    #[cfg(feature = "lucide")]
    LuSpellCheck,
    #[cfg(feature = "lucide")]
    LuSprayCan,
    #[cfg(feature = "lucide")]
    LuSprout,
    #[cfg(feature = "lucide")]
    LuSquare,
    #[cfg(feature = "lucide")]
    LuSquareArrowDown,
    #[cfg(feature = "lucide")]
    LuSquareArrowDownLeft,
    #[cfg(feature = "lucide")]
    LuSquareArrowDownRight,
    #[cfg(feature = "lucide")]
    LuSquareArrowLeft,
    #[cfg(feature = "lucide")]
    LuSquareArrowOutDownLeft,
    #[cfg(feature = "lucide")]
    LuSquareArrowOutDownRight,
    #[cfg(feature = "lucide")]
    LuSquareArrowOutUpLeft,
    #[cfg(feature = "lucide")]
    LuSquareArrowOutUpRight,
    #[cfg(feature = "lucide")]
    LuSquareArrowRight,
    #[cfg(feature = "lucide")]
    LuSquareArrowRightEnter,
    #[cfg(feature = "lucide")]
    LuSquareArrowRightExit,
    #[cfg(feature = "lucide")]
    LuSquareArrowUp,
    #[cfg(feature = "lucide")]
    LuSquareArrowUpLeft,
    #[cfg(feature = "lucide")]
    LuSquareArrowUpRight,
    #[cfg(feature = "lucide")]
    LuSquareCheck,
    #[cfg(feature = "lucide")]
    LuSquareCheckBig,
    #[cfg(feature = "lucide")]
    LuSquareChevronDown,
    #[cfg(feature = "lucide")]
    LuSquareChevronLeft,
    #[cfg(feature = "lucide")]
    LuSquareChevronRight,
    #[cfg(feature = "lucide")]
    LuSquareChevronUp,
    #[cfg(feature = "lucide")]
    LuSquareCode,
    #[cfg(feature = "lucide")]
    LuSquareDashed,
    #[cfg(feature = "lucide")]
    LuSquareDot,
    #[cfg(feature = "lucide")]
    LuSquareMinus,
    #[cfg(feature = "lucide")]
    LuSquarePause,
    #[cfg(feature = "lucide")]
    LuSquarePen,
    #[cfg(feature = "lucide")]
    LuSquarePlay,
    #[cfg(feature = "lucide")]
    LuSquarePlus,
    #[cfg(feature = "lucide")]
    LuSquareSlash,
    #[cfg(feature = "lucide")]
    LuSquareStop,
    #[cfg(feature = "lucide")]
    LuSquareTerminal,
    #[cfg(feature = "lucide")]
    LuSquareUser,
    #[cfg(feature = "lucide")]
    LuSquareUserRound,
    #[cfg(feature = "lucide")]
    LuSquareX,
    #[cfg(feature = "lucide")]
    LuStamp,
    #[cfg(feature = "lucide")]
    LuStar,
    #[cfg(feature = "lucide")]
    LuStarCheck,
    #[cfg(feature = "lucide")]
    LuStarHalf,
    #[cfg(feature = "lucide")]
    LuStarMinus,
    #[cfg(feature = "lucide")]
    LuStarOff,
    #[cfg(feature = "lucide")]
    LuStarPlus,
    #[cfg(feature = "lucide")]
    LuStarX,
    #[cfg(feature = "lucide")]
    LuStepBack,
    #[cfg(feature = "lucide")]
    LuStepForward,
    #[cfg(feature = "lucide")]
    LuStethoscope,
    #[cfg(feature = "lucide")]
    LuStickyNote,
    #[cfg(feature = "lucide")]
    LuStore,
    #[cfg(feature = "lucide")]
    LuStrikethrough,
    #[cfg(feature = "lucide")]
    LuSubscript,
    #[cfg(feature = "lucide")]
    LuSun,
    #[cfg(feature = "lucide")]
    LuSunDim,
    #[cfg(feature = "lucide")]
    LuSunMedium,
    #[cfg(feature = "lucide")]
    LuSunMoon,
    #[cfg(feature = "lucide")]
    LuSunSnow,
    #[cfg(feature = "lucide")]
    LuSunrise,
    #[cfg(feature = "lucide")]
    LuSunset,
    #[cfg(feature = "lucide")]
    LuSuperscript,
    #[cfg(feature = "lucide")]
    LuSwissFranc,
    #[cfg(feature = "lucide")]
    LuSwords,
    #[cfg(feature = "lucide")]
    LuTable,
    #[cfg(feature = "lucide")]
    LuTablet,
    #[cfg(feature = "lucide")]
    LuTag,
    #[cfg(feature = "lucide")]
    LuTagPlus,
    #[cfg(feature = "lucide")]
    LuTagX,
    #[cfg(feature = "lucide")]
    LuTags,
    #[cfg(feature = "lucide")]
    LuTarget,
    #[cfg(feature = "lucide")]
    LuTelescope,
    #[cfg(feature = "lucide")]
    LuTent,
    #[cfg(feature = "lucide")]
    LuTerminal,
    #[cfg(feature = "lucide")]
    LuTextCursor,
    #[cfg(feature = "lucide")]
    LuTextInitial,
    #[cfg(feature = "lucide")]
    LuTextQuote,
    #[cfg(feature = "lucide")]
    LuTextSearch,
    #[cfg(feature = "lucide")]
    LuThermometer,
    #[cfg(feature = "lucide")]
    LuThermometerSun,
    #[cfg(feature = "lucide")]
    LuThumbsDown,
    #[cfg(feature = "lucide")]
    LuThumbsUp,
    #[cfg(feature = "lucide")]
    LuTicket,
    #[cfg(feature = "lucide")]
    LuTicketCheck,
    #[cfg(feature = "lucide")]
    LuTicketMinus,
    #[cfg(feature = "lucide")]
    LuTicketPercent,
    #[cfg(feature = "lucide")]
    LuTicketPlus,
    #[cfg(feature = "lucide")]
    LuTicketSlash,
    #[cfg(feature = "lucide")]
    LuTicketX,
    #[cfg(feature = "lucide")]
    LuTimer,
    #[cfg(feature = "lucide")]
    LuTimerOff,
    #[cfg(feature = "lucide")]
    LuTimerReset,
    #[cfg(feature = "lucide")]
    LuToggleLeft,
    #[cfg(feature = "lucide")]
    LuToggleRight,
    #[cfg(feature = "lucide")]
    LuTornado,
    #[cfg(feature = "lucide")]
    LuTrafficCone,
    #[cfg(feature = "lucide")]
    LuTrash,
    #[cfg(feature = "lucide")]
    LuTrash2,
    #[cfg(feature = "lucide")]
    LuTrendingDown,
    #[cfg(feature = "lucide")]
    LuTrendingUp,
    #[cfg(feature = "lucide")]
    LuTrendingUpDown,
    #[cfg(feature = "lucide")]
    LuTriangle,
    #[cfg(feature = "lucide")]
    LuTriangleAlert,
    #[cfg(feature = "lucide")]
    LuTriangleDashed,
    #[cfg(feature = "lucide")]
    LuTriangleRight,
    #[cfg(feature = "lucide")]
    LuTrophy,
    #[cfg(feature = "lucide")]
    LuTruck,
    #[cfg(feature = "lucide")]
    LuTurkishLira,
    #[cfg(feature = "lucide")]
    LuTv,
    #[cfg(feature = "lucide")]
    LuTvMinimal,
    #[cfg(feature = "lucide")]
    LuTwitter,
    #[cfg(feature = "lucide")]
    LuType,
    #[cfg(feature = "lucide")]
    LuUmbrella,
    #[cfg(feature = "lucide")]
    LuUnderline,
    #[cfg(feature = "lucide")]
    LuUndo,
    #[cfg(feature = "lucide")]
    LuUnfoldVertical,
    #[cfg(feature = "lucide")]
    LuUniversity,
    #[cfg(feature = "lucide")]
    LuUnlink,
    #[cfg(feature = "lucide")]
    LuUpload,
    #[cfg(feature = "lucide")]
    LuUsb,
    #[cfg(feature = "lucide")]
    LuUser,
    #[cfg(feature = "lucide")]
    LuUserCheck,
    #[cfg(feature = "lucide")]
    LuUserCog,
    #[cfg(feature = "lucide")]
    LuUserGroup,
    #[cfg(feature = "lucide")]
    LuUserKey,
    #[cfg(feature = "lucide")]
    LuUserLock,
    #[cfg(feature = "lucide")]
    LuUserMinus,
    #[cfg(feature = "lucide")]
    LuUserPen,
    #[cfg(feature = "lucide")]
    LuUserPlus,
    #[cfg(feature = "lucide")]
    LuUserRound,
    #[cfg(feature = "lucide")]
    LuUserRoundArrowLeft,
    #[cfg(feature = "lucide")]
    LuUserRoundCheck,
    #[cfg(feature = "lucide")]
    LuUserRoundCog,
    #[cfg(feature = "lucide")]
    LuUserRoundGroup,
    #[cfg(feature = "lucide")]
    LuUserRoundKey,
    #[cfg(feature = "lucide")]
    LuUserRoundMinus,
    #[cfg(feature = "lucide")]
    LuUserRoundPen,
    #[cfg(feature = "lucide")]
    LuUserRoundPlus,
    #[cfg(feature = "lucide")]
    LuUserRoundSearch,
    #[cfg(feature = "lucide")]
    LuUserRoundX,
    #[cfg(feature = "lucide")]
    LuUserSearch,
    #[cfg(feature = "lucide")]
    LuUserShield,
    #[cfg(feature = "lucide")]
    LuUserStar,
    #[cfg(feature = "lucide")]
    LuUserX,
    #[cfg(feature = "lucide")]
    LuUsers,
    #[cfg(feature = "lucide")]
    LuUsersRound,
    #[cfg(feature = "lucide")]
    LuUtensils,
    #[cfg(feature = "lucide")]
    LuVariable,
    #[cfg(feature = "lucide")]
    LuVault,
    #[cfg(feature = "lucide")]
    LuVenus,
    #[cfg(feature = "lucide")]
    LuVideo,
    #[cfg(feature = "lucide")]
    LuVideoOff,
    #[cfg(feature = "lucide")]
    LuVolume,
    #[cfg(feature = "lucide")]
    LuVolume1,
    #[cfg(feature = "lucide")]
    LuVolume2,
    #[cfg(feature = "lucide")]
    LuVolumeOff,
    #[cfg(feature = "lucide")]
    LuVolumeX,
    #[cfg(feature = "lucide")]
    LuWallet,
    #[cfg(feature = "lucide")]
    LuWalletCards,
    #[cfg(feature = "lucide")]
    LuWalletMinimal,
    #[cfg(feature = "lucide")]
    LuWandSparkles,
    #[cfg(feature = "lucide")]
    LuWarehouse,
    #[cfg(feature = "lucide")]
    LuWatch,
    #[cfg(feature = "lucide")]
    LuWaypoints,
    #[cfg(feature = "lucide")]
    LuWebcam,
    #[cfg(feature = "lucide")]
    LuWebcamOff,
    #[cfg(feature = "lucide")]
    LuWebhook,
    #[cfg(feature = "lucide")]
    LuWebhookOff,
    #[cfg(feature = "lucide")]
    LuWifi,
    #[cfg(feature = "lucide")]
    LuWifiCog,
    #[cfg(feature = "lucide")]
    LuWifiHigh,
    #[cfg(feature = "lucide")]
    LuWifiLow,
    #[cfg(feature = "lucide")]
    LuWifiOff,
    #[cfg(feature = "lucide")]
    LuWifiPen,
    #[cfg(feature = "lucide")]
    LuWifiSync,
    #[cfg(feature = "lucide")]
    LuWifiZero,
    #[cfg(feature = "lucide")]
    LuWind,
    #[cfg(feature = "lucide")]
    LuWorkflow,
    #[cfg(feature = "lucide")]
    LuWrapText,
    #[cfg(feature = "lucide")]
    LuWrench,
    #[cfg(feature = "lucide")]
    LuX,
    #[cfg(feature = "lucide")]
    LuZap,
    #[cfg(feature = "lucide")]
    LuZoomIn,
    #[cfg(feature = "lucide")]
    LuZoomOut,
    #[cfg(feature = "huge")]
    HuActivity,
    #[cfg(feature = "huge")]
    HuAdd01,
    #[cfg(feature = "huge")]
    HuAddCircle,
    #[cfg(feature = "huge")]
    HuAddSquare,
    #[cfg(feature = "huge")]
    HuAlert02,
    #[cfg(feature = "huge")]
    HuAlertCircle,
    #[cfg(feature = "huge")]
    HuAlertDiamond,
    #[cfg(feature = "huge")]
    HuAlertSquare,
    #[cfg(feature = "huge")]
    HuAnalytics01,
    #[cfg(feature = "huge")]
    HuAnalyticsDown,
    #[cfg(feature = "huge")]
    HuAnalyticsUp,
    #[cfg(feature = "huge")]
    HuAngry,
    #[cfg(feature = "huge")]
    HuApi,
    #[cfg(feature = "huge")]
    HuApple,
    #[cfg(feature = "huge")]
    HuApple01,
    #[cfg(feature = "huge")]
    HuAppleFinder,
    #[cfg(feature = "huge")]
    HuAppleIntelligence,
    #[cfg(feature = "huge")]
    HuAppleMusic,
    #[cfg(feature = "huge")]
    HuAppleNews,
    #[cfg(feature = "huge")]
    HuAppleReminder,
    #[cfg(feature = "huge")]
    HuAppleStocks,
    #[cfg(feature = "huge")]
    HuAppleVisionPro,
    #[cfg(feature = "huge")]
    HuArrowAllDirection,
    #[cfg(feature = "huge")]
    HuArrowDown02,
    #[cfg(feature = "huge")]
    HuArrowDownDouble,
    #[cfg(feature = "huge")]
    HuArrowDownLeft01,
    #[cfg(feature = "huge")]
    HuArrowDownRight01,
    #[cfg(feature = "huge")]
    HuArrowDownToLine,
    #[cfg(feature = "huge")]
    HuArrowLeft02,
    #[cfg(feature = "huge")]
    HuArrowLeftDouble,
    #[cfg(feature = "huge")]
    HuArrowLeftRight,
    #[cfg(feature = "huge")]
    HuArrowLeftToLine,
    #[cfg(feature = "huge")]
    HuArrowRight02,
    #[cfg(feature = "huge")]
    HuArrowRightDouble,
    #[cfg(feature = "huge")]
    HuArrowUp02,
    #[cfg(feature = "huge")]
    HuArrowUpDouble,
    #[cfg(feature = "huge")]
    HuArrowUpDown,
    #[cfg(feature = "huge")]
    HuArrowUpLeft01,
    #[cfg(feature = "huge")]
    HuArrowUpRight01,
    #[cfg(feature = "huge")]
    HuArrowUpToLine,
    #[cfg(feature = "huge")]
    HuAttachment01,
    #[cfg(feature = "huge")]
    HuAward01,
    #[cfg(feature = "huge")]
    HuBackward01,
    #[cfg(feature = "huge")]
    HuBadgeAlert,
    #[cfg(feature = "huge")]
    HuBadgeCheck,
    #[cfg(feature = "huge")]
    HuBadgeInfo,
    #[cfg(feature = "huge")]
    HuBadgeMinus,
    #[cfg(feature = "huge")]
    HuBadgePlus,
    #[cfg(feature = "huge")]
    HuBadgeQuestionMark,
    #[cfg(feature = "huge")]
    HuBadgeX,
    #[cfg(feature = "huge")]
    HuBank,
    #[cfg(feature = "huge")]
    HuBarcode,
    #[cfg(feature = "huge")]
    HuBehance02,
    #[cfg(feature = "huge")]
    HuBellDot,
    #[cfg(feature = "huge")]
    HuBellMinus,
    #[cfg(feature = "huge")]
    HuBellPlus,
    #[cfg(feature = "huge")]
    HuBellRing,
    #[cfg(feature = "huge")]
    HuBlocks,
    #[cfg(feature = "huge")]
    HuBlogger,
    #[cfg(feature = "huge")]
    HuBluesky,
    #[cfg(feature = "huge")]
    HuBook01,
    #[cfg(feature = "huge")]
    HuBookOpen01,
    #[cfg(feature = "huge")]
    HuBookmark,
    #[cfg(feature = "huge")]
    HuBookmarkCheck,
    #[cfg(feature = "huge")]
    HuBookmarkMinus,
    #[cfg(feature = "huge")]
    HuBookmarkRemove,
    #[cfg(feature = "huge")]
    HuBot,
    #[cfg(feature = "huge")]
    HuBotOff,
    #[cfg(feature = "huge")]
    HuBraces,
    #[cfg(feature = "huge")]
    HuBriefcase01,
    #[cfg(feature = "huge")]
    HuBrowser,
    #[cfg(feature = "huge")]
    HuBug01,
    #[cfg(feature = "huge")]
    HuBuilding01,
    #[cfg(feature = "huge")]
    HuCalculator,
    #[cfg(feature = "huge")]
    HuCalendar01,
    #[cfg(feature = "huge")]
    HuCalendarAdd01,
    #[cfg(feature = "huge")]
    HuCalendarCheck01,
    #[cfg(feature = "huge")]
    HuCalendarMinus01,
    #[cfg(feature = "huge")]
    HuCalendarOff,
    #[cfg(feature = "huge")]
    HuCalendarRemove01,
    #[cfg(feature = "huge")]
    HuCamera01,
    #[cfg(feature = "huge")]
    HuCameraOff01,
    #[cfg(feature = "huge")]
    HuCancel01,
    #[cfg(feature = "huge")]
    HuCancelCircle,
    #[cfg(feature = "huge")]
    HuCancelSquare,
    #[cfg(feature = "huge")]
    HuChartLine,
    #[cfg(feature = "huge")]
    HuChat01,
    #[cfg(feature = "huge")]
    HuChatGpt,
    #[cfg(feature = "huge")]
    HuCheck,
    #[cfg(feature = "huge")]
    HuCheckCheck,
    #[cfg(feature = "huge")]
    HuCheckList,
    #[cfg(feature = "huge")]
    HuCheckmarkCircle01,
    #[cfg(feature = "huge")]
    HuCheckmarkSquare01,
    #[cfg(feature = "huge")]
    HuChevronDown,
    #[cfg(feature = "huge")]
    HuChevronLeft,
    #[cfg(feature = "huge")]
    HuChevronRight,
    #[cfg(feature = "huge")]
    HuChevronUp,
    #[cfg(feature = "huge")]
    HuClaude,
    #[cfg(feature = "huge")]
    HuClock01,
    #[cfg(feature = "huge")]
    HuCode,
    #[cfg(feature = "huge")]
    HuCodeXml,
    #[cfg(feature = "huge")]
    HuCoffee01,
    #[cfg(feature = "huge")]
    HuCoffee02,
    #[cfg(feature = "huge")]
    HuCoffee03,
    #[cfg(feature = "huge")]
    HuCoffeeBeans,
    #[cfg(feature = "huge")]
    HuCollapse,
    #[cfg(feature = "huge")]
    HuCommand,
    #[cfg(feature = "huge")]
    HuCommandLine,
    #[cfg(feature = "huge")]
    HuCompass01,
    #[cfg(feature = "huge")]
    HuCompass02,
    #[cfg(feature = "huge")]
    HuComponent,
    #[cfg(feature = "huge")]
    HuConfused,
    #[cfg(feature = "huge")]
    HuCookie,
    #[cfg(feature = "huge")]
    HuCopilot,
    #[cfg(feature = "huge")]
    HuCopy,
    #[cfg(feature = "huge")]
    HuCopyCheck,
    #[cfg(feature = "huge")]
    HuCornerDownLeft,
    #[cfg(feature = "huge")]
    HuCornerDownRight,
    #[cfg(feature = "huge")]
    HuCornerLeftDown,
    #[cfg(feature = "huge")]
    HuCornerLeftUp,
    #[cfg(feature = "huge")]
    HuCornerRightDown,
    #[cfg(feature = "huge")]
    HuCornerRightUp,
    #[cfg(feature = "huge")]
    HuCornerUpLeft,
    #[cfg(feature = "huge")]
    HuCornerUpRight,
    #[cfg(feature = "huge")]
    HuCoupon01,
    #[cfg(feature = "huge")]
    HuCpu,
    #[cfg(feature = "huge")]
    HuCreditCard,
    #[cfg(feature = "huge")]
    HuCursor01,
    #[cfg(feature = "huge")]
    HuCursorPointer01,
    #[cfg(feature = "huge")]
    HuDashboard01,
    #[cfg(feature = "huge")]
    HuDashboard02,
    #[cfg(feature = "huge")]
    HuDashboard03,
    #[cfg(feature = "huge")]
    HuDatabase01,
    #[cfg(feature = "huge")]
    HuDeepseek,
    #[cfg(feature = "huge")]
    HuDelete02,
    #[cfg(feature = "huge")]
    HuDeliveryBox01,
    #[cfg(feature = "huge")]
    HuDeliveryTracking01,
    #[cfg(feature = "huge")]
    HuDeliveryTruck01,
    #[cfg(feature = "huge")]
    HuDiscord,
    #[cfg(feature = "huge")]
    HuDiscountTag01,
    #[cfg(feature = "huge")]
    HuDownload,
    #[cfg(feature = "huge")]
    HuDribbble,
    #[cfg(feature = "huge")]
    HuEdit02,
    #[cfg(feature = "huge")]
    HuExpand,
    #[cfg(feature = "huge")]
    HuEye,
    #[cfg(feature = "huge")]
    HuEyeOff,
    #[cfg(feature = "huge")]
    HuFacebook,
    #[cfg(feature = "huge")]
    HuFacebook01,
    #[cfg(feature = "huge")]
    HuFigma,
    #[cfg(feature = "huge")]
    HuFile01,
    #[cfg(feature = "huge")]
    HuFileAdd,
    #[cfg(feature = "huge")]
    HuFileBlock,
    #[cfg(feature = "huge")]
    HuFileCheck,
    #[cfg(feature = "huge")]
    HuFileDown,
    #[cfg(feature = "huge")]
    HuFileRemove,
    #[cfg(feature = "huge")]
    HuFileUp,
    #[cfg(feature = "huge")]
    HuFilm01,
    #[cfg(feature = "huge")]
    HuFilter,
    #[cfg(feature = "huge")]
    HuFilterAdd,
    #[cfg(feature = "huge")]
    HuFilterRemove,
    #[cfg(feature = "huge")]
    HuFingerPrint,
    #[cfg(feature = "huge")]
    HuFingerPrintAdd,
    #[cfg(feature = "huge")]
    HuFingerPrintCheck,
    #[cfg(feature = "huge")]
    HuFingerPrintRemove,
    #[cfg(feature = "huge")]
    HuFingerPrintScan,
    #[cfg(feature = "huge")]
    HuFire,
    #[cfg(feature = "huge")]
    HuFlag01,
    #[cfg(feature = "huge")]
    HuFlagOff,
    #[cfg(feature = "huge")]
    HuFlash,
    #[cfg(feature = "huge")]
    HuFlashOff,
    #[cfg(feature = "huge")]
    HuFolder01,
    #[cfg(feature = "huge")]
    HuFolderAdd,
    #[cfg(feature = "huge")]
    HuFolderCheck,
    #[cfg(feature = "huge")]
    HuFolderMinus,
    #[cfg(feature = "huge")]
    HuFolderOff,
    #[cfg(feature = "huge")]
    HuFolderRemove,
    #[cfg(feature = "huge")]
    HuForward01,
    #[cfg(feature = "huge")]
    HuFullScreen,
    #[cfg(feature = "huge")]
    HuGift,
    #[cfg(feature = "huge")]
    HuGitBranch,
    #[cfg(feature = "huge")]
    HuGitCommit,
    #[cfg(feature = "huge")]
    HuGitFork,
    #[cfg(feature = "huge")]
    HuGitMerge,
    #[cfg(feature = "huge")]
    HuGitPullRequest,
    #[cfg(feature = "huge")]
    HuGithub,
    #[cfg(feature = "huge")]
    HuGlobe02,
    #[cfg(feature = "huge")]
    HuGoogle,
    #[cfg(feature = "huge")]
    HuGoogleDoc,
    #[cfg(feature = "huge")]
    HuGoogleDrive,
    #[cfg(feature = "huge")]
    HuGoogleGemini,
    #[cfg(feature = "huge")]
    HuGoogleHome,
    #[cfg(feature = "huge")]
    HuGoogleLens,
    #[cfg(feature = "huge")]
    HuGoogleMaps,
    #[cfg(feature = "huge")]
    HuGooglePhotos,
    #[cfg(feature = "huge")]
    HuGoogleSheet,
    #[cfg(feature = "huge")]
    HuGridView,
    #[cfg(feature = "huge")]
    HuGrok,
    #[cfg(feature = "huge")]
    HuGrok02,
    #[cfg(feature = "huge")]
    HuHandshake,
    #[cfg(feature = "huge")]
    HuHeadphoneOff,
    #[cfg(feature = "huge")]
    HuHeadphones,
    #[cfg(feature = "huge")]
    HuHeart,
    #[cfg(feature = "huge")]
    HuHeartAdd,
    #[cfg(feature = "huge")]
    HuHeartCheck,
    #[cfg(feature = "huge")]
    HuHeartMinus,
    #[cfg(feature = "huge")]
    HuHeartOff,
    #[cfg(feature = "huge")]
    HuHeartRemove,
    #[cfg(feature = "huge")]
    HuHelpCircle,
    #[cfg(feature = "huge")]
    HuHelpSquare,
    #[cfg(feature = "huge")]
    HuHome01,
    #[cfg(feature = "huge")]
    HuHome02,
    #[cfg(feature = "huge")]
    HuHourglass,
    #[cfg(feature = "huge")]
    HuHourglassOff,
    #[cfg(feature = "huge")]
    HuId,
    #[cfg(feature = "huge")]
    HuIdVerified,
    #[cfg(feature = "huge")]
    HuIdea01,
    #[cfg(feature = "huge")]
    HuImage01,
    #[cfg(feature = "huge")]
    HuImageAdd01,
    #[cfg(feature = "huge")]
    HuImageOff,
    #[cfg(feature = "huge")]
    HuImageRemove01,
    #[cfg(feature = "huge")]
    HuInformationCircle,
    #[cfg(feature = "huge")]
    HuInformationDiamond,
    #[cfg(feature = "huge")]
    HuInformationSquare,
    #[cfg(feature = "huge")]
    HuInstagram,
    #[cfg(feature = "huge")]
    HuInvoice01,
    #[cfg(feature = "huge")]
    HuKanban,
    #[cfg(feature = "huge")]
    HuKey01,
    #[cfg(feature = "huge")]
    HuKey02,
    #[cfg(feature = "huge")]
    HuKeyboard,
    #[cfg(feature = "huge")]
    HuKeyboardOff,
    #[cfg(feature = "huge")]
    HuKimiAi,
    #[cfg(feature = "huge")]
    HuLaugh,
    #[cfg(feature = "huge")]
    HuLayers01,
    #[cfg(feature = "huge")]
    HuLayout01,
    #[cfg(feature = "huge")]
    HuLayout02,
    #[cfg(feature = "huge")]
    HuLayout03,
    #[cfg(feature = "huge")]
    HuLayout04,
    #[cfg(feature = "huge")]
    HuLayout05,
    #[cfg(feature = "huge")]
    HuLayout06,
    #[cfg(feature = "huge")]
    HuLayout07,
    #[cfg(feature = "huge")]
    HuLayoutAlignBottom,
    #[cfg(feature = "huge")]
    HuLayoutAlignLeft,
    #[cfg(feature = "huge")]
    HuLayoutAlignRight,
    #[cfg(feature = "huge")]
    HuLayoutAlignTop,
    #[cfg(feature = "huge")]
    HuLayoutDashboard,
    #[cfg(feature = "huge")]
    HuLayoutGrid,
    #[cfg(feature = "huge")]
    HuLayoutList,
    #[cfg(feature = "huge")]
    HuLayoutPanelLeft,
    #[cfg(feature = "huge")]
    HuLayoutPanelTop,
    #[cfg(feature = "huge")]
    HuLayoutTemplate,
    #[cfg(feature = "huge")]
    HuLayoutThreeColumn,
    #[cfg(feature = "huge")]
    HuLayoutThreeRow,
    #[cfg(feature = "huge")]
    HuLayoutTwoColumn,
    #[cfg(feature = "huge")]
    HuLayoutTwoRow,
    #[cfg(feature = "huge")]
    HuLeftToRightListBullet,
    #[cfg(feature = "huge")]
    HuLeftToRightListNumber,
    #[cfg(feature = "huge")]
    HuLightbulb,
    #[cfg(feature = "huge")]
    HuLightbulbOff,
    #[cfg(feature = "huge")]
    HuLink01,
    #[cfg(feature = "huge")]
    HuLinkOff,
    #[cfg(feature = "huge")]
    HuLinkedin01,
    #[cfg(feature = "huge")]
    HuListView,
    #[cfg(feature = "huge")]
    HuLoading01,
    #[cfg(feature = "huge")]
    HuLoading02,
    #[cfg(feature = "huge")]
    HuLocation01,
    #[cfg(feature = "huge")]
    HuLocationAdd01,
    #[cfg(feature = "huge")]
    HuLocationCheck01,
    #[cfg(feature = "huge")]
    HuLocationRemove01,
    #[cfg(feature = "huge")]
    HuLockKeyhole,
    #[cfg(feature = "huge")]
    HuLockKeyholeOpen,
    #[cfg(feature = "huge")]
    HuLockOpen,
    #[cfg(feature = "huge")]
    HuLockPassword,
    #[cfg(feature = "huge")]
    HuLogin01,
    #[cfg(feature = "huge")]
    HuLogout01,
    #[cfg(feature = "huge")]
    HuMail01,
    #[cfg(feature = "huge")]
    HuMailAdd01,
    #[cfg(feature = "huge")]
    HuMailCheck,
    #[cfg(feature = "huge")]
    HuMailMinus01,
    #[cfg(feature = "huge")]
    HuMailOpen01,
    #[cfg(feature = "huge")]
    HuMailRemove01,
    #[cfg(feature = "huge")]
    HuMastodon,
    #[cfg(feature = "huge")]
    HuMaximizeScreen,
    #[cfg(feature = "huge")]
    HuMediumSquare,
    #[cfg(feature = "huge")]
    HuMegaphone01,
    #[cfg(feature = "huge")]
    HuMegaphoneOff,
    #[cfg(feature = "huge")]
    HuMenu01,
    #[cfg(feature = "huge")]
    HuMenu02,
    #[cfg(feature = "huge")]
    HuMessage01,
    #[cfg(feature = "huge")]
    HuMic01,
    #[cfg(feature = "huge")]
    HuMicOff01,
    #[cfg(feature = "huge")]
    HuMicrosoft,
    #[cfg(feature = "huge")]
    HuMicrosoftAdmin,
    #[cfg(feature = "huge")]
    HuMinimizeScreen,
    #[cfg(feature = "huge")]
    HuMinusSign,
    #[cfg(feature = "huge")]
    HuMinusSignCircle,
    #[cfg(feature = "huge")]
    HuMinusSignSquare,
    #[cfg(feature = "huge")]
    HuMistral,
    #[cfg(feature = "huge")]
    HuMoneyBag01,
    #[cfg(feature = "huge")]
    HuMoon01,
    #[cfg(feature = "huge")]
    HuMoreHorizontal,
    #[cfg(feature = "huge")]
    HuMoreVertical,
    #[cfg(feature = "huge")]
    HuMousePointerClick01,
    #[cfg(feature = "huge")]
    HuMusic01,
    #[cfg(feature = "huge")]
    HuMusicNote01,
    #[cfg(feature = "huge")]
    HuNeutral,
    #[cfg(feature = "huge")]
    HuNewTwitter,
    #[cfg(feature = "huge")]
    HuNewTwitterRectangle,
    #[cfg(feature = "huge")]
    HuNewspaper,
    #[cfg(feature = "huge")]
    HuNotebook01,
    #[cfg(feature = "huge")]
    HuNotification,
    #[cfg(feature = "huge")]
    HuNotification02,
    #[cfg(feature = "huge")]
    HuNotificationOff,
    #[cfg(feature = "huge")]
    HuNotificationOff02,
    #[cfg(feature = "huge")]
    HuOffice365,
    #[cfg(feature = "huge")]
    HuPackageDelivered,
    #[cfg(feature = "huge")]
    HuPaintBrush01,
    #[cfg(feature = "huge")]
    HuPalette,
    #[cfg(feature = "huge")]
    HuPanelBottom,
    #[cfg(feature = "huge")]
    HuPanelBottomClose,
    #[cfg(feature = "huge")]
    HuPanelBottomOpen,
    #[cfg(feature = "huge")]
    HuPanelLeft,
    #[cfg(feature = "huge")]
    HuPanelLeftClose,
    #[cfg(feature = "huge")]
    HuPanelLeftOpen,
    #[cfg(feature = "huge")]
    HuPanelRight,
    #[cfg(feature = "huge")]
    HuPanelRightClose,
    #[cfg(feature = "huge")]
    HuPanelRightOpen,
    #[cfg(feature = "huge")]
    HuPanelTop,
    #[cfg(feature = "huge")]
    HuPanelTopClose,
    #[cfg(feature = "huge")]
    HuPanelTopOpen,
    #[cfg(feature = "huge")]
    HuPassport,
    #[cfg(feature = "huge")]
    HuPassportExpired,
    #[cfg(feature = "huge")]
    HuPassportValid,
    #[cfg(feature = "huge")]
    HuPasswordValidation,
    #[cfg(feature = "huge")]
    HuPause,
    #[cfg(feature = "huge")]
    HuPaymentSuccess01,
    #[cfg(feature = "huge")]
    HuPen01,
    #[cfg(feature = "huge")]
    HuPencil,
    #[cfg(feature = "huge")]
    HuPencilOff,
    #[cfg(feature = "huge")]
    HuPercent,
    #[cfg(feature = "huge")]
    HuPerplexityAi,
    #[cfg(feature = "huge")]
    HuPhone,
    #[cfg(feature = "huge")]
    HuPhoneIncoming,
    #[cfg(feature = "huge")]
    HuPhoneMissed,
    #[cfg(feature = "huge")]
    HuPhoneOff,
    #[cfg(feature = "huge")]
    HuPhoneOutgoing,
    #[cfg(feature = "huge")]
    HuPinterest,
    #[cfg(feature = "huge")]
    HuPlay,
    #[cfg(feature = "huge")]
    HuPlaylist01,
    #[cfg(feature = "huge")]
    HuPodcast,
    #[cfg(feature = "huge")]
    HuPrinter,
    #[cfg(feature = "huge")]
    HuPrinterOff,
    #[cfg(feature = "huge")]
    HuQrCode01,
    #[cfg(feature = "huge")]
    HuQrCodeScan,
    #[cfg(feature = "huge")]
    HuQuote,
    #[cfg(feature = "huge")]
    HuQwen,
    #[cfg(feature = "huge")]
    HuReceipt,
    #[cfg(feature = "huge")]
    HuReddit,
    #[cfg(feature = "huge")]
    HuRedo,
    #[cfg(feature = "huge")]
    HuRefresh01,
    #[cfg(feature = "huge")]
    HuRepeat,
    #[cfg(feature = "huge")]
    HuRepeatOff,
    #[cfg(feature = "huge")]
    HuRepeatOne01,
    #[cfg(feature = "huge")]
    HuRepository,
    #[cfg(feature = "huge")]
    HuReturnRequest,
    #[cfg(feature = "huge")]
    HuRocket01,
    #[cfg(feature = "huge")]
    HuSad01,
    #[cfg(feature = "huge")]
    HuSave,
    #[cfg(feature = "huge")]
    HuSaveOff,
    #[cfg(feature = "huge")]
    HuScan,
    #[cfg(feature = "huge")]
    HuScissor01,
    #[cfg(feature = "huge")]
    HuScroll01,
    #[cfg(feature = "huge")]
    HuSearch,
    #[cfg(feature = "huge")]
    HuSecurityBlock,
    #[cfg(feature = "huge")]
    HuSecurityCheck,
    #[cfg(feature = "huge")]
    HuSecurityLock,
    #[cfg(feature = "huge")]
    HuSecurityWarning,
    #[cfg(feature = "huge")]
    HuSend,
    #[cfg(feature = "huge")]
    HuServer,
    #[cfg(feature = "huge")]
    HuServerOff,
    #[cfg(feature = "huge")]
    HuSettings01,
    #[cfg(feature = "huge")]
    HuSettings02,
    #[cfg(feature = "huge")]
    HuShare01,
    #[cfg(feature = "huge")]
    HuShield01,
    #[cfg(feature = "huge")]
    HuShield02,
    #[cfg(feature = "huge")]
    HuShieldAlert,
    #[cfg(feature = "huge")]
    HuShieldCheck,
    #[cfg(feature = "huge")]
    HuShieldMinus,
    #[cfg(feature = "huge")]
    HuShieldOff,
    #[cfg(feature = "huge")]
    HuShieldPlus,
    #[cfg(feature = "huge")]
    HuShieldX,
    #[cfg(feature = "huge")]
    HuShoppingBag01,
    #[cfg(feature = "huge")]
    HuShoppingBagAdd,
    #[cfg(feature = "huge")]
    HuShoppingBagCheck,
    #[cfg(feature = "huge")]
    HuShoppingBagRemove,
    #[cfg(feature = "huge")]
    HuShoppingBasket01,
    #[cfg(feature = "huge")]
    HuShoppingBasketAdd01,
    #[cfg(feature = "huge")]
    HuShoppingBasketRemove01,
    #[cfg(feature = "huge")]
    HuShoppingCart01,
    #[cfg(feature = "huge")]
    HuShoppingCartAdd01,
    #[cfg(feature = "huge")]
    HuShoppingCartCheck01,
    #[cfg(feature = "huge")]
    HuShoppingCartRemove01,
    #[cfg(feature = "huge")]
    HuShuffle,
    #[cfg(feature = "huge")]
    HuSidebarBottom,
    #[cfg(feature = "huge")]
    HuSidebarLeft,
    #[cfg(feature = "huge")]
    HuSidebarRight,
    #[cfg(feature = "huge")]
    HuSidebarTop,
    #[cfg(feature = "huge")]
    HuSiri,
    #[cfg(feature = "huge")]
    HuSiriNew,
    #[cfg(feature = "huge")]
    HuSkype,
    #[cfg(feature = "huge")]
    HuSlack,
    #[cfg(feature = "huge")]
    HuSlidersHorizontal,
    #[cfg(feature = "huge")]
    HuSlidersVertical,
    #[cfg(feature = "huge")]
    HuSmile,
    #[cfg(feature = "huge")]
    HuSnapchat,
    #[cfg(feature = "huge")]
    HuSorting01,
    #[cfg(feature = "huge")]
    HuSortingDown,
    #[cfg(feature = "huge")]
    HuSortingUp,
    #[cfg(feature = "huge")]
    HuSparkle,
    #[cfg(feature = "huge")]
    HuSparkles,
    #[cfg(feature = "huge")]
    HuSpeaker01,
    #[cfg(feature = "huge")]
    HuSpotify,
    #[cfg(feature = "huge")]
    HuStar,
    #[cfg(feature = "huge")]
    HuStarOff,
    #[cfg(feature = "huge")]
    HuStop,
    #[cfg(feature = "huge")]
    HuStore01,
    #[cfg(feature = "huge")]
    HuStoreAdd01,
    #[cfg(feature = "huge")]
    HuStoreRemove01,
    #[cfg(feature = "huge")]
    HuSun01,
    #[cfg(feature = "huge")]
    HuTable,
    #[cfg(feature = "huge")]
    HuTag01,
    #[cfg(feature = "huge")]
    HuTarget01,
    #[cfg(feature = "huge")]
    HuTask01,
    #[cfg(feature = "huge")]
    HuTaskAdd01,
    #[cfg(feature = "huge")]
    HuTaskRemove01,
    #[cfg(feature = "huge")]
    HuTelegram,
    #[cfg(feature = "huge")]
    HuTerminal,
    #[cfg(feature = "huge")]
    HuText,
    #[cfg(feature = "huge")]
    HuTextAlignCenter,
    #[cfg(feature = "huge")]
    HuTextAlignJustify,
    #[cfg(feature = "huge")]
    HuTextAlignLeft,
    #[cfg(feature = "huge")]
    HuTextAlignRight,
    #[cfg(feature = "huge")]
    HuTextBold,
    #[cfg(feature = "huge")]
    HuTextFont,
    #[cfg(feature = "huge")]
    HuTextIndentLess,
    #[cfg(feature = "huge")]
    HuTextIndentMore,
    #[cfg(feature = "huge")]
    HuTextItalic,
    #[cfg(feature = "huge")]
    HuTextStrikethrough,
    #[cfg(feature = "huge")]
    HuTextUnderline,
    #[cfg(feature = "huge")]
    HuThreads,
    #[cfg(feature = "huge")]
    HuThreadsRectangle,
    #[cfg(feature = "huge")]
    HuThumbsDown,
    #[cfg(feature = "huge")]
    HuThumbsUp,
    #[cfg(feature = "huge")]
    HuTiktok,
    #[cfg(feature = "huge")]
    HuTimer01,
    #[cfg(feature = "huge")]
    HuTimerOff,
    #[cfg(feature = "huge")]
    HuTimerReset,
    #[cfg(feature = "huge")]
    HuToggleOff,
    #[cfg(feature = "huge")]
    HuToggleOn,
    #[cfg(feature = "huge")]
    HuTrophy,
    #[cfg(feature = "huge")]
    HuTwitch,
    #[cfg(feature = "huge")]
    HuTwitter,
    #[cfg(feature = "huge")]
    HuTwitterSquare,
    #[cfg(feature = "huge")]
    HuUndo,
    #[cfg(feature = "huge")]
    HuUpload01,
    #[cfg(feature = "huge")]
    HuUser,
    #[cfg(feature = "huge")]
    HuUserAdd01,
    #[cfg(feature = "huge")]
    HuUserBlock01,
    #[cfg(feature = "huge")]
    HuUserCheck01,
    #[cfg(feature = "huge")]
    HuUserCircle,
    #[cfg(feature = "huge")]
    HuUserGroup,
    #[cfg(feature = "huge")]
    HuUserMinus01,
    #[cfg(feature = "huge")]
    HuUserRemove01,
    #[cfg(feature = "huge")]
    HuUserSettings01,
    #[cfg(feature = "huge")]
    HuVideo01,
    #[cfg(feature = "huge")]
    HuVideo02,
    #[cfg(feature = "huge")]
    HuVideoOff,
    #[cfg(feature = "huge")]
    HuVkSquare,
    #[cfg(feature = "huge")]
    HuVolume01,
    #[cfg(feature = "huge")]
    HuVolumeHigh,
    #[cfg(feature = "huge")]
    HuVolumeMinus,
    #[cfg(feature = "huge")]
    HuVolumeMute01,
    #[cfg(feature = "huge")]
    HuVolumeMute02,
    #[cfg(feature = "huge")]
    HuVolumeOff,
    #[cfg(feature = "huge")]
    HuVolumeUp,
    #[cfg(feature = "huge")]
    HuWallet01,
    #[cfg(feature = "huge")]
    HuWalletAdd01,
    #[cfg(feature = "huge")]
    HuWalletRemove01,
    #[cfg(feature = "huge")]
    HuWaze,
    #[cfg(feature = "huge")]
    HuWebhook,
    #[cfg(feature = "huge")]
    HuWebhookOff,
    #[cfg(feature = "huge")]
    HuWhatsapp,
    #[cfg(feature = "huge")]
    HuWifi01,
    #[cfg(feature = "huge")]
    HuWifiOff01,
    #[cfg(feature = "huge")]
    HuWindowsNew,
    #[cfg(feature = "huge")]
    HuWindowsOld,
    #[cfg(feature = "huge")]
    HuWorkflow,
    #[cfg(feature = "huge")]
    HuWpsOffice,
    #[cfg(feature = "huge")]
    HuWpsOfficeRectangle,
    #[cfg(feature = "huge")]
    HuYoutube,
    #[cfg(feature = "huge")]
    HuZoomIn,
    #[cfg(feature = "huge")]
    HuZoomOut,
}

impl Icon {
    /// All enabled icons in deterministic order.
    pub const ALL: &'static [Self] = &[
        #[cfg(feature = "lucide")]
        Self::LuAArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuAArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuAccessibility,
        #[cfg(feature = "lucide")]
        Self::LuActivity,
        #[cfg(feature = "lucide")]
        Self::LuAlarmClock,
        #[cfg(feature = "lucide")]
        Self::LuAlarmClockCheck,
        #[cfg(feature = "lucide")]
        Self::LuAlarmClockMinus,
        #[cfg(feature = "lucide")]
        Self::LuAlarmClockOff,
        #[cfg(feature = "lucide")]
        Self::LuAlarmClockPlus,
        #[cfg(feature = "lucide")]
        Self::LuAlignCenter,
        #[cfg(feature = "lucide")]
        Self::LuAlignJustify,
        #[cfg(feature = "lucide")]
        Self::LuAlignLeft,
        #[cfg(feature = "lucide")]
        Self::LuAlignRight,
        #[cfg(feature = "lucide")]
        Self::LuAnchor,
        #[cfg(feature = "lucide")]
        Self::LuAngry,
        #[cfg(feature = "lucide")]
        Self::LuAnnoyed,
        #[cfg(feature = "lucide")]
        Self::LuAppWindow,
        #[cfg(feature = "lucide")]
        Self::LuArchive,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigDown,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigDownDash,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigLeft,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigLeftDash,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigRight,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigRightDash,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigUp,
        #[cfg(feature = "lucide")]
        Self::LuArrowBigUpDash,
        #[cfg(feature = "lucide")]
        Self::LuArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuArrowDown01,
        #[cfg(feature = "lucide")]
        Self::LuArrowDown10,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownAZ,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownFromLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownNarrowWide,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownRight,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownToDot,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownToLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownUp,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownWideNarrow,
        #[cfg(feature = "lucide")]
        Self::LuArrowDownZA,
        #[cfg(feature = "lucide")]
        Self::LuArrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuArrowLeftFromLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowLeftRight,
        #[cfg(feature = "lucide")]
        Self::LuArrowLeftToLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowRight,
        #[cfg(feature = "lucide")]
        Self::LuArrowRightFromLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowRightLeft,
        #[cfg(feature = "lucide")]
        Self::LuArrowRightToLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuArrowUp01,
        #[cfg(feature = "lucide")]
        Self::LuArrowUp10,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpAZ,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpDown,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpFromDot,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpFromLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpNarrowWide,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpRight,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpToLine,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpWideNarrow,
        #[cfg(feature = "lucide")]
        Self::LuArrowUpZA,
        #[cfg(feature = "lucide")]
        Self::LuAtSign,
        #[cfg(feature = "lucide")]
        Self::LuAtom,
        #[cfg(feature = "lucide")]
        Self::LuAudioLines,
        #[cfg(feature = "lucide")]
        Self::LuAudioLinesOff,
        #[cfg(feature = "lucide")]
        Self::LuAudioLinesX,
        #[cfg(feature = "lucide")]
        Self::LuAudioWaveform,
        #[cfg(feature = "lucide")]
        Self::LuBadgeCent,
        #[cfg(feature = "lucide")]
        Self::LuBadgeCheck,
        #[cfg(feature = "lucide")]
        Self::LuBadgeDollarSign,
        #[cfg(feature = "lucide")]
        Self::LuBadgeInfo,
        #[cfg(feature = "lucide")]
        Self::LuBadgePercent,
        #[cfg(feature = "lucide")]
        Self::LuBaggageClaim,
        #[cfg(feature = "lucide")]
        Self::LuBan,
        #[cfg(feature = "lucide")]
        Self::LuBanknote,
        #[cfg(feature = "lucide")]
        Self::LuBanknoteArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuBanknoteArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuBanknoteCheck,
        #[cfg(feature = "lucide")]
        Self::LuBanknoteX,
        #[cfg(feature = "lucide")]
        Self::LuBarcode,
        #[cfg(feature = "lucide")]
        Self::LuBattery,
        #[cfg(feature = "lucide")]
        Self::LuBatteryCharging,
        #[cfg(feature = "lucide")]
        Self::LuBatteryFull,
        #[cfg(feature = "lucide")]
        Self::LuBatteryLow,
        #[cfg(feature = "lucide")]
        Self::LuBatteryMedium,
        #[cfg(feature = "lucide")]
        Self::LuBatteryPlus,
        #[cfg(feature = "lucide")]
        Self::LuBatteryWarning,
        #[cfg(feature = "lucide")]
        Self::LuBell,
        #[cfg(feature = "lucide")]
        Self::LuBellDot,
        #[cfg(feature = "lucide")]
        Self::LuBellElectric,
        #[cfg(feature = "lucide")]
        Self::LuBellMinus,
        #[cfg(feature = "lucide")]
        Self::LuBellOff,
        #[cfg(feature = "lucide")]
        Self::LuBellPlus,
        #[cfg(feature = "lucide")]
        Self::LuBellRing,
        #[cfg(feature = "lucide")]
        Self::LuBicepsFlexed,
        #[cfg(feature = "lucide")]
        Self::LuBike,
        #[cfg(feature = "lucide")]
        Self::LuBitcoin,
        #[cfg(feature = "lucide")]
        Self::LuBlend,
        #[cfg(feature = "lucide")]
        Self::LuBlocks,
        #[cfg(feature = "lucide")]
        Self::LuBluetooth,
        #[cfg(feature = "lucide")]
        Self::LuBold,
        #[cfg(feature = "lucide")]
        Self::LuBolt,
        #[cfg(feature = "lucide")]
        Self::LuBookOpen,
        #[cfg(feature = "lucide")]
        Self::LuBookOpenCheck,
        #[cfg(feature = "lucide")]
        Self::LuBookOpenText,
        #[cfg(feature = "lucide")]
        Self::LuBookmark,
        #[cfg(feature = "lucide")]
        Self::LuBookmarkCheck,
        #[cfg(feature = "lucide")]
        Self::LuBookmarkMinus,
        #[cfg(feature = "lucide")]
        Self::LuBookmarkOff,
        #[cfg(feature = "lucide")]
        Self::LuBookmarkPlus,
        #[cfg(feature = "lucide")]
        Self::LuBookmarkX,
        #[cfg(feature = "lucide")]
        Self::LuBot,
        #[cfg(feature = "lucide")]
        Self::LuBox,
        #[cfg(feature = "lucide")]
        Self::LuBoxes,
        #[cfg(feature = "lucide")]
        Self::LuBrain,
        #[cfg(feature = "lucide")]
        Self::LuBriefcase,
        #[cfg(feature = "lucide")]
        Self::LuBringToFront,
        #[cfg(feature = "lucide")]
        Self::LuBug,
        #[cfg(feature = "lucide")]
        Self::LuBugOff,
        #[cfg(feature = "lucide")]
        Self::LuBugPlay,
        #[cfg(feature = "lucide")]
        Self::LuBuilding,
        #[cfg(feature = "lucide")]
        Self::LuBuilding2,
        #[cfg(feature = "lucide")]
        Self::LuBuildingComplex,
        #[cfg(feature = "lucide")]
        Self::LuBuildingComplexPlus,
        #[cfg(feature = "lucide")]
        Self::LuCalculator,
        #[cfg(feature = "lucide")]
        Self::LuCalendar,
        #[cfg(feature = "lucide")]
        Self::LuCalendarArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuCalendarArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuCalendarCheck,
        #[cfg(feature = "lucide")]
        Self::LuCalendarChevronsRight,
        #[cfg(feature = "lucide")]
        Self::LuCalendarClock,
        #[cfg(feature = "lucide")]
        Self::LuCalendarCog,
        #[cfg(feature = "lucide")]
        Self::LuCalendarDays,
        #[cfg(feature = "lucide")]
        Self::LuCalendarFold,
        #[cfg(feature = "lucide")]
        Self::LuCalendarHeart,
        #[cfg(feature = "lucide")]
        Self::LuCalendarMinus,
        #[cfg(feature = "lucide")]
        Self::LuCalendarOff,
        #[cfg(feature = "lucide")]
        Self::LuCalendarPlus,
        #[cfg(feature = "lucide")]
        Self::LuCalendarRange,
        #[cfg(feature = "lucide")]
        Self::LuCalendarSearch,
        #[cfg(feature = "lucide")]
        Self::LuCalendarSync,
        #[cfg(feature = "lucide")]
        Self::LuCalendarX,
        #[cfg(feature = "lucide")]
        Self::LuCalendars,
        #[cfg(feature = "lucide")]
        Self::LuCamera,
        #[cfg(feature = "lucide")]
        Self::LuCameraOff,
        #[cfg(feature = "lucide")]
        Self::LuCaptions,
        #[cfg(feature = "lucide")]
        Self::LuCar,
        #[cfg(feature = "lucide")]
        Self::LuCaseLower,
        #[cfg(feature = "lucide")]
        Self::LuCaseSensitive,
        #[cfg(feature = "lucide")]
        Self::LuCaseUpper,
        #[cfg(feature = "lucide")]
        Self::LuCast,
        #[cfg(feature = "lucide")]
        Self::LuCat,
        #[cfg(feature = "lucide")]
        Self::LuCctv,
        #[cfg(feature = "lucide")]
        Self::LuCctvOff,
        #[cfg(feature = "lucide")]
        Self::LuChartArea,
        #[cfg(feature = "lucide")]
        Self::LuChartBar,
        #[cfg(feature = "lucide")]
        Self::LuChartBarBig,
        #[cfg(feature = "lucide")]
        Self::LuChartBarDecreasing,
        #[cfg(feature = "lucide")]
        Self::LuChartBarIncreasing,
        #[cfg(feature = "lucide")]
        Self::LuChartCandlestick,
        #[cfg(feature = "lucide")]
        Self::LuChartColumn,
        #[cfg(feature = "lucide")]
        Self::LuChartColumnBig,
        #[cfg(feature = "lucide")]
        Self::LuChartColumnDecreasing,
        #[cfg(feature = "lucide")]
        Self::LuChartColumnIncreasing,
        #[cfg(feature = "lucide")]
        Self::LuChartGantt,
        #[cfg(feature = "lucide")]
        Self::LuChartLine,
        #[cfg(feature = "lucide")]
        Self::LuChartNetwork,
        #[cfg(feature = "lucide")]
        Self::LuChartNoAxesColumn,
        #[cfg(feature = "lucide")]
        Self::LuChartNoAxesCombined,
        #[cfg(feature = "lucide")]
        Self::LuChartPie,
        #[cfg(feature = "lucide")]
        Self::LuChartScatter,
        #[cfg(feature = "lucide")]
        Self::LuChartSpline,
        #[cfg(feature = "lucide")]
        Self::LuCheck,
        #[cfg(feature = "lucide")]
        Self::LuCheckCheck,
        #[cfg(feature = "lucide")]
        Self::LuChevronDown,
        #[cfg(feature = "lucide")]
        Self::LuChevronFirst,
        #[cfg(feature = "lucide")]
        Self::LuChevronLast,
        #[cfg(feature = "lucide")]
        Self::LuChevronLeft,
        #[cfg(feature = "lucide")]
        Self::LuChevronRight,
        #[cfg(feature = "lucide")]
        Self::LuChevronUp,
        #[cfg(feature = "lucide")]
        Self::LuChevronsDown,
        #[cfg(feature = "lucide")]
        Self::LuChevronsDownUp,
        #[cfg(feature = "lucide")]
        Self::LuChevronsLeft,
        #[cfg(feature = "lucide")]
        Self::LuChevronsLeftRight,
        #[cfg(feature = "lucide")]
        Self::LuChevronsLeftRightEllipsis,
        #[cfg(feature = "lucide")]
        Self::LuChevronsRight,
        #[cfg(feature = "lucide")]
        Self::LuChevronsRightLeft,
        #[cfg(feature = "lucide")]
        Self::LuChevronsUp,
        #[cfg(feature = "lucide")]
        Self::LuChevronsUpDown,
        #[cfg(feature = "lucide")]
        Self::LuChrome,
        #[cfg(feature = "lucide")]
        Self::LuCircle,
        #[cfg(feature = "lucide")]
        Self::LuCircleAlert,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowOutDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowOutDownRight,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowOutUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowOutUpRight,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowRight,
        #[cfg(feature = "lucide")]
        Self::LuCircleArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuCircleCheck,
        #[cfg(feature = "lucide")]
        Self::LuCircleCheckBig,
        #[cfg(feature = "lucide")]
        Self::LuCircleChevronDown,
        #[cfg(feature = "lucide")]
        Self::LuCircleChevronLeft,
        #[cfg(feature = "lucide")]
        Self::LuCircleChevronRight,
        #[cfg(feature = "lucide")]
        Self::LuCircleChevronUp,
        #[cfg(feature = "lucide")]
        Self::LuCircleDashed,
        #[cfg(feature = "lucide")]
        Self::LuCircleDollarSign,
        #[cfg(feature = "lucide")]
        Self::LuCircleDot,
        #[cfg(feature = "lucide")]
        Self::LuCircleEllipsis,
        #[cfg(feature = "lucide")]
        Self::LuCircleEuro,
        #[cfg(feature = "lucide")]
        Self::LuCircleMinus,
        #[cfg(feature = "lucide")]
        Self::LuCircleOff,
        #[cfg(feature = "lucide")]
        Self::LuCirclePause,
        #[cfg(feature = "lucide")]
        Self::LuCirclePercent,
        #[cfg(feature = "lucide")]
        Self::LuCirclePlay,
        #[cfg(feature = "lucide")]
        Self::LuCirclePlus,
        #[cfg(feature = "lucide")]
        Self::LuCirclePoundSterling,
        #[cfg(feature = "lucide")]
        Self::LuCirclePower,
        #[cfg(feature = "lucide")]
        Self::LuCircleQuestionMark,
        #[cfg(feature = "lucide")]
        Self::LuCircleSlash,
        #[cfg(feature = "lucide")]
        Self::LuCircleSlash2,
        #[cfg(feature = "lucide")]
        Self::LuCircleStar,
        #[cfg(feature = "lucide")]
        Self::LuCircleStop,
        #[cfg(feature = "lucide")]
        Self::LuCircleUser,
        #[cfg(feature = "lucide")]
        Self::LuCircleUserRound,
        #[cfg(feature = "lucide")]
        Self::LuCircleX,
        #[cfg(feature = "lucide")]
        Self::LuClapperboard,
        #[cfg(feature = "lucide")]
        Self::LuClipboard,
        #[cfg(feature = "lucide")]
        Self::LuClipboardCheck,
        #[cfg(feature = "lucide")]
        Self::LuClipboardClock,
        #[cfg(feature = "lucide")]
        Self::LuClipboardList,
        #[cfg(feature = "lucide")]
        Self::LuClipboardPaste,
        #[cfg(feature = "lucide")]
        Self::LuClock,
        #[cfg(feature = "lucide")]
        Self::LuClockAlert,
        #[cfg(feature = "lucide")]
        Self::LuClockArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuClockArrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuClockArrowRight,
        #[cfg(feature = "lucide")]
        Self::LuClockArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuClockCheck,
        #[cfg(feature = "lucide")]
        Self::LuClockFading,
        #[cfg(feature = "lucide")]
        Self::LuClockPlus,
        #[cfg(feature = "lucide")]
        Self::LuCloud,
        #[cfg(feature = "lucide")]
        Self::LuCloudCheck,
        #[cfg(feature = "lucide")]
        Self::LuCloudDownload,
        #[cfg(feature = "lucide")]
        Self::LuCloudDrizzle,
        #[cfg(feature = "lucide")]
        Self::LuCloudFog,
        #[cfg(feature = "lucide")]
        Self::LuCloudHail,
        #[cfg(feature = "lucide")]
        Self::LuCloudLightning,
        #[cfg(feature = "lucide")]
        Self::LuCloudMoon,
        #[cfg(feature = "lucide")]
        Self::LuCloudMoonRain,
        #[cfg(feature = "lucide")]
        Self::LuCloudOff,
        #[cfg(feature = "lucide")]
        Self::LuCloudRain,
        #[cfg(feature = "lucide")]
        Self::LuCloudRainWind,
        #[cfg(feature = "lucide")]
        Self::LuCloudSnow,
        #[cfg(feature = "lucide")]
        Self::LuCloudSun,
        #[cfg(feature = "lucide")]
        Self::LuCloudSunRain,
        #[cfg(feature = "lucide")]
        Self::LuCloudSync,
        #[cfg(feature = "lucide")]
        Self::LuCloudUpload,
        #[cfg(feature = "lucide")]
        Self::LuCloudy,
        #[cfg(feature = "lucide")]
        Self::LuCode,
        #[cfg(feature = "lucide")]
        Self::LuCodeXml,
        #[cfg(feature = "lucide")]
        Self::LuCoffee,
        #[cfg(feature = "lucide")]
        Self::LuCoins,
        #[cfg(feature = "lucide")]
        Self::LuColumns2,
        #[cfg(feature = "lucide")]
        Self::LuColumns3,
        #[cfg(feature = "lucide")]
        Self::LuColumns4,
        #[cfg(feature = "lucide")]
        Self::LuCommand,
        #[cfg(feature = "lucide")]
        Self::LuCompass,
        #[cfg(feature = "lucide")]
        Self::LuComponent,
        #[cfg(feature = "lucide")]
        Self::LuContact,
        #[cfg(feature = "lucide")]
        Self::LuContactRound,
        #[cfg(feature = "lucide")]
        Self::LuContrast,
        #[cfg(feature = "lucide")]
        Self::LuCookie,
        #[cfg(feature = "lucide")]
        Self::LuCopy,
        #[cfg(feature = "lucide")]
        Self::LuCopyCheck,
        #[cfg(feature = "lucide")]
        Self::LuCopyPlus,
        #[cfg(feature = "lucide")]
        Self::LuCornerDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuCornerDownRight,
        #[cfg(feature = "lucide")]
        Self::LuCornerLeftDown,
        #[cfg(feature = "lucide")]
        Self::LuCornerLeftUp,
        #[cfg(feature = "lucide")]
        Self::LuCornerRightDown,
        #[cfg(feature = "lucide")]
        Self::LuCornerRightUp,
        #[cfg(feature = "lucide")]
        Self::LuCornerUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuCornerUpRight,
        #[cfg(feature = "lucide")]
        Self::LuCpu,
        #[cfg(feature = "lucide")]
        Self::LuCreditCard,
        #[cfg(feature = "lucide")]
        Self::LuCreditCardCheck,
        #[cfg(feature = "lucide")]
        Self::LuCreditCardMinus,
        #[cfg(feature = "lucide")]
        Self::LuCreditCardPlus,
        #[cfg(feature = "lucide")]
        Self::LuCreditCardReader,
        #[cfg(feature = "lucide")]
        Self::LuCreditCardX,
        #[cfg(feature = "lucide")]
        Self::LuCrop,
        #[cfg(feature = "lucide")]
        Self::LuCrown,
        #[cfg(feature = "lucide")]
        Self::LuDatabase,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseBackup,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseCheck,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseMinus,
        #[cfg(feature = "lucide")]
        Self::LuDatabasePlus,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseSearch,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseX,
        #[cfg(feature = "lucide")]
        Self::LuDatabaseZap,
        #[cfg(feature = "lucide")]
        Self::LuDelete,
        #[cfg(feature = "lucide")]
        Self::LuDiamond,
        #[cfg(feature = "lucide")]
        Self::LuDiamondMinus,
        #[cfg(feature = "lucide")]
        Self::LuDiamondPercent,
        #[cfg(feature = "lucide")]
        Self::LuDiamondPlus,
        #[cfg(feature = "lucide")]
        Self::LuDice5,
        #[cfg(feature = "lucide")]
        Self::LuDiff,
        #[cfg(feature = "lucide")]
        Self::LuDisc,
        #[cfg(feature = "lucide")]
        Self::LuDisc2,
        #[cfg(feature = "lucide")]
        Self::LuDisc3,
        #[cfg(feature = "lucide")]
        Self::LuDiscAlbum,
        #[cfg(feature = "lucide")]
        Self::LuDog,
        #[cfg(feature = "lucide")]
        Self::LuDollarSign,
        #[cfg(feature = "lucide")]
        Self::LuDoorOpen,
        #[cfg(feature = "lucide")]
        Self::LuDownload,
        #[cfg(feature = "lucide")]
        Self::LuDroplet,
        #[cfg(feature = "lucide")]
        Self::LuDroplets,
        #[cfg(feature = "lucide")]
        Self::LuDrum,
        #[cfg(feature = "lucide")]
        Self::LuDumbbell,
        #[cfg(feature = "lucide")]
        Self::LuEllipsis,
        #[cfg(feature = "lucide")]
        Self::LuEllipsisVertical,
        #[cfg(feature = "lucide")]
        Self::LuEraser,
        #[cfg(feature = "lucide")]
        Self::LuEuro,
        #[cfg(feature = "lucide")]
        Self::LuExpand,
        #[cfg(feature = "lucide")]
        Self::LuExternalLink,
        #[cfg(feature = "lucide")]
        Self::LuEye,
        #[cfg(feature = "lucide")]
        Self::LuEyeClosed,
        #[cfg(feature = "lucide")]
        Self::LuEyeOff,
        #[cfg(feature = "lucide")]
        Self::LuFacebook,
        #[cfg(feature = "lucide")]
        Self::LuFactory,
        #[cfg(feature = "lucide")]
        Self::LuFastForward,
        #[cfg(feature = "lucide")]
        Self::LuFeather,
        #[cfg(feature = "lucide")]
        Self::LuFigma,
        #[cfg(feature = "lucide")]
        Self::LuFile,
        #[cfg(feature = "lucide")]
        Self::LuFileArchive,
        #[cfg(feature = "lucide")]
        Self::LuFileCheck,
        #[cfg(feature = "lucide")]
        Self::LuFileClock,
        #[cfg(feature = "lucide")]
        Self::LuFileCode,
        #[cfg(feature = "lucide")]
        Self::LuFileDown,
        #[cfg(feature = "lucide")]
        Self::LuFileHeart,
        #[cfg(feature = "lucide")]
        Self::LuFileImage,
        #[cfg(feature = "lucide")]
        Self::LuFileKey,
        #[cfg(feature = "lucide")]
        Self::LuFileLock,
        #[cfg(feature = "lucide")]
        Self::LuFileMinus,
        #[cfg(feature = "lucide")]
        Self::LuFileMusic,
        #[cfg(feature = "lucide")]
        Self::LuFilePen,
        #[cfg(feature = "lucide")]
        Self::LuFilePlus,
        #[cfg(feature = "lucide")]
        Self::LuFileScan,
        #[cfg(feature = "lucide")]
        Self::LuFileSearch,
        #[cfg(feature = "lucide")]
        Self::LuFileSpreadsheet,
        #[cfg(feature = "lucide")]
        Self::LuFileTerminal,
        #[cfg(feature = "lucide")]
        Self::LuFileText,
        #[cfg(feature = "lucide")]
        Self::LuFileType,
        #[cfg(feature = "lucide")]
        Self::LuFileUp,
        #[cfg(feature = "lucide")]
        Self::LuFileX,
        #[cfg(feature = "lucide")]
        Self::LuFiles,
        #[cfg(feature = "lucide")]
        Self::LuFilm,
        #[cfg(feature = "lucide")]
        Self::LuFilter,
        #[cfg(feature = "lucide")]
        Self::LuFingerprintPattern,
        #[cfg(feature = "lucide")]
        Self::LuFish,
        #[cfg(feature = "lucide")]
        Self::LuFlag,
        #[cfg(feature = "lucide")]
        Self::LuFlagOff,
        #[cfg(feature = "lucide")]
        Self::LuFlagTriangleRight,
        #[cfg(feature = "lucide")]
        Self::LuFlame,
        #[cfg(feature = "lucide")]
        Self::LuFlaskConical,
        #[cfg(feature = "lucide")]
        Self::LuFoldVertical,
        #[cfg(feature = "lucide")]
        Self::LuFolder,
        #[cfg(feature = "lucide")]
        Self::LuFolderCheck,
        #[cfg(feature = "lucide")]
        Self::LuFolderClosed,
        #[cfg(feature = "lucide")]
        Self::LuFolderDot,
        #[cfg(feature = "lucide")]
        Self::LuFolderHeart,
        #[cfg(feature = "lucide")]
        Self::LuFolderKey,
        #[cfg(feature = "lucide")]
        Self::LuFolderLock,
        #[cfg(feature = "lucide")]
        Self::LuFolderMinus,
        #[cfg(feature = "lucide")]
        Self::LuFolderOpen,
        #[cfg(feature = "lucide")]
        Self::LuFolderPlus,
        #[cfg(feature = "lucide")]
        Self::LuFolderSearch,
        #[cfg(feature = "lucide")]
        Self::LuFolderTree,
        #[cfg(feature = "lucide")]
        Self::LuFolderX,
        #[cfg(feature = "lucide")]
        Self::LuFootprints,
        #[cfg(feature = "lucide")]
        Self::LuFramer,
        #[cfg(feature = "lucide")]
        Self::LuFullscreen,
        #[cfg(feature = "lucide")]
        Self::LuFunnelX,
        #[cfg(feature = "lucide")]
        Self::LuGalleryHorizontal,
        #[cfg(feature = "lucide")]
        Self::LuGamepad,
        #[cfg(feature = "lucide")]
        Self::LuGauge,
        #[cfg(feature = "lucide")]
        Self::LuGem,
        #[cfg(feature = "lucide")]
        Self::LuGeorgianLari,
        #[cfg(feature = "lucide")]
        Self::LuGhost,
        #[cfg(feature = "lucide")]
        Self::LuGift,
        #[cfg(feature = "lucide")]
        Self::LuGitBranch,
        #[cfg(feature = "lucide")]
        Self::LuGitBranchMinus,
        #[cfg(feature = "lucide")]
        Self::LuGitBranchPlus,
        #[cfg(feature = "lucide")]
        Self::LuGitCommitHorizontal,
        #[cfg(feature = "lucide")]
        Self::LuGitCommitVertical,
        #[cfg(feature = "lucide")]
        Self::LuGitCompare,
        #[cfg(feature = "lucide")]
        Self::LuGitCompareArrows,
        #[cfg(feature = "lucide")]
        Self::LuGitFork,
        #[cfg(feature = "lucide")]
        Self::LuGitGraph,
        #[cfg(feature = "lucide")]
        Self::LuGitMerge,
        #[cfg(feature = "lucide")]
        Self::LuGitMergeConflict,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequest,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequestArrow,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequestClosed,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequestCreate,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequestCreateArrow,
        #[cfg(feature = "lucide")]
        Self::LuGitPullRequestDraft,
        #[cfg(feature = "lucide")]
        Self::LuGithub,
        #[cfg(feature = "lucide")]
        Self::LuGitlab,
        #[cfg(feature = "lucide")]
        Self::LuGlobe,
        #[cfg(feature = "lucide")]
        Self::LuGlobeLock,
        #[cfg(feature = "lucide")]
        Self::LuGraduationCap,
        #[cfg(feature = "lucide")]
        Self::LuGrid2x2,
        #[cfg(feature = "lucide")]
        Self::LuGrid2x2Check,
        #[cfg(feature = "lucide")]
        Self::LuGrid2x2Plus,
        #[cfg(feature = "lucide")]
        Self::LuGrid2x2X,
        #[cfg(feature = "lucide")]
        Self::LuGrid3x2,
        #[cfg(feature = "lucide")]
        Self::LuGrid3x3,
        #[cfg(feature = "lucide")]
        Self::LuGripVertical,
        #[cfg(feature = "lucide")]
        Self::LuGuitar,
        #[cfg(feature = "lucide")]
        Self::LuHammer,
        #[cfg(feature = "lucide")]
        Self::LuHand,
        #[cfg(feature = "lucide")]
        Self::LuHandCoins,
        #[cfg(feature = "lucide")]
        Self::LuHandHeart,
        #[cfg(feature = "lucide")]
        Self::LuHandshake,
        #[cfg(feature = "lucide")]
        Self::LuHardDrive,
        #[cfg(feature = "lucide")]
        Self::LuHardDriveDownload,
        #[cfg(feature = "lucide")]
        Self::LuHardDriveUpload,
        #[cfg(feature = "lucide")]
        Self::LuHash,
        #[cfg(feature = "lucide")]
        Self::LuHaze,
        #[cfg(feature = "lucide")]
        Self::LuHeading,
        #[cfg(feature = "lucide")]
        Self::LuHeading1,
        #[cfg(feature = "lucide")]
        Self::LuHeading2,
        #[cfg(feature = "lucide")]
        Self::LuHeading3,
        #[cfg(feature = "lucide")]
        Self::LuHeading4,
        #[cfg(feature = "lucide")]
        Self::LuHeading5,
        #[cfg(feature = "lucide")]
        Self::LuHeading6,
        #[cfg(feature = "lucide")]
        Self::LuHeadphoneOff,
        #[cfg(feature = "lucide")]
        Self::LuHeadphones,
        #[cfg(feature = "lucide")]
        Self::LuHeadset,
        #[cfg(feature = "lucide")]
        Self::LuHeart,
        #[cfg(feature = "lucide")]
        Self::LuHeartCrack,
        #[cfg(feature = "lucide")]
        Self::LuHeartHandshake,
        #[cfg(feature = "lucide")]
        Self::LuHeartMinus,
        #[cfg(feature = "lucide")]
        Self::LuHeartOff,
        #[cfg(feature = "lucide")]
        Self::LuHeartPlus,
        #[cfg(feature = "lucide")]
        Self::LuHeartPulse,
        #[cfg(feature = "lucide")]
        Self::LuHeartX,
        #[cfg(feature = "lucide")]
        Self::LuHexagon,
        #[cfg(feature = "lucide")]
        Self::LuHighlighter,
        #[cfg(feature = "lucide")]
        Self::LuHistory,
        #[cfg(feature = "lucide")]
        Self::LuHospital,
        #[cfg(feature = "lucide")]
        Self::LuHotel,
        #[cfg(feature = "lucide")]
        Self::LuHourglass,
        #[cfg(feature = "lucide")]
        Self::LuHouse,
        #[cfg(feature = "lucide")]
        Self::LuHouseCog,
        #[cfg(feature = "lucide")]
        Self::LuHouseHeart,
        #[cfg(feature = "lucide")]
        Self::LuHousePlug,
        #[cfg(feature = "lucide")]
        Self::LuHousePlus,
        #[cfg(feature = "lucide")]
        Self::LuHouseWifi,
        #[cfg(feature = "lucide")]
        Self::LuImage,
        #[cfg(feature = "lucide")]
        Self::LuImageOff,
        #[cfg(feature = "lucide")]
        Self::LuImagePlus,
        #[cfg(feature = "lucide")]
        Self::LuInbox,
        #[cfg(feature = "lucide")]
        Self::LuIndentDecrease,
        #[cfg(feature = "lucide")]
        Self::LuIndentIncrease,
        #[cfg(feature = "lucide")]
        Self::LuIndianRupee,
        #[cfg(feature = "lucide")]
        Self::LuInfinity,
        #[cfg(feature = "lucide")]
        Self::LuInfo,
        #[cfg(feature = "lucide")]
        Self::LuInstagram,
        #[cfg(feature = "lucide")]
        Self::LuItalic,
        #[cfg(feature = "lucide")]
        Self::LuJapaneseYen,
        #[cfg(feature = "lucide")]
        Self::LuKanban,
        #[cfg(feature = "lucide")]
        Self::LuKey,
        #[cfg(feature = "lucide")]
        Self::LuKeyRound,
        #[cfg(feature = "lucide")]
        Self::LuKeySquare,
        #[cfg(feature = "lucide")]
        Self::LuKeyboard,
        #[cfg(feature = "lucide")]
        Self::LuLandmark,
        #[cfg(feature = "lucide")]
        Self::LuLanguages,
        #[cfg(feature = "lucide")]
        Self::LuLaptop,
        #[cfg(feature = "lucide")]
        Self::LuLaptopMinimal,
        #[cfg(feature = "lucide")]
        Self::LuLaptopMinimalCheck,
        #[cfg(feature = "lucide")]
        Self::LuLayers,
        #[cfg(feature = "lucide")]
        Self::LuLayoutDashboard,
        #[cfg(feature = "lucide")]
        Self::LuLayoutGrid,
        #[cfg(feature = "lucide")]
        Self::LuLayoutList,
        #[cfg(feature = "lucide")]
        Self::LuLayoutPanelLeft,
        #[cfg(feature = "lucide")]
        Self::LuLayoutPanelTop,
        #[cfg(feature = "lucide")]
        Self::LuLayoutTemplate,
        #[cfg(feature = "lucide")]
        Self::LuLeaf,
        #[cfg(feature = "lucide")]
        Self::LuLifeBuoy,
        #[cfg(feature = "lucide")]
        Self::LuLightbulb,
        #[cfg(feature = "lucide")]
        Self::LuLink,
        #[cfg(feature = "lucide")]
        Self::LuLinkedin,
        #[cfg(feature = "lucide")]
        Self::LuList,
        #[cfg(feature = "lucide")]
        Self::LuListCheck,
        #[cfg(feature = "lucide")]
        Self::LuListChecks,
        #[cfg(feature = "lucide")]
        Self::LuListChevronsDownUp,
        #[cfg(feature = "lucide")]
        Self::LuListChevronsUpDown,
        #[cfg(feature = "lucide")]
        Self::LuListCollapse,
        #[cfg(feature = "lucide")]
        Self::LuListEnd,
        #[cfg(feature = "lucide")]
        Self::LuListFilter,
        #[cfg(feature = "lucide")]
        Self::LuListFilterPlus,
        #[cfg(feature = "lucide")]
        Self::LuListMinus,
        #[cfg(feature = "lucide")]
        Self::LuListOrdered,
        #[cfg(feature = "lucide")]
        Self::LuListPlus,
        #[cfg(feature = "lucide")]
        Self::LuListStart,
        #[cfg(feature = "lucide")]
        Self::LuListTodo,
        #[cfg(feature = "lucide")]
        Self::LuListTree,
        #[cfg(feature = "lucide")]
        Self::LuListX,
        #[cfg(feature = "lucide")]
        Self::LuLoader,
        #[cfg(feature = "lucide")]
        Self::LuLoaderCircle,
        #[cfg(feature = "lucide")]
        Self::LuLocate,
        #[cfg(feature = "lucide")]
        Self::LuLocateFixed,
        #[cfg(feature = "lucide")]
        Self::LuLocateOff,
        #[cfg(feature = "lucide")]
        Self::LuLock,
        #[cfg(feature = "lucide")]
        Self::LuLockKeyhole,
        #[cfg(feature = "lucide")]
        Self::LuLockKeyholeOpen,
        #[cfg(feature = "lucide")]
        Self::LuLockOpen,
        #[cfg(feature = "lucide")]
        Self::LuLogIn,
        #[cfg(feature = "lucide")]
        Self::LuLogOut,
        #[cfg(feature = "lucide")]
        Self::LuMagnet,
        #[cfg(feature = "lucide")]
        Self::LuMail,
        #[cfg(feature = "lucide")]
        Self::LuMailCheck,
        #[cfg(feature = "lucide")]
        Self::LuMailClock,
        #[cfg(feature = "lucide")]
        Self::LuMailMinus,
        #[cfg(feature = "lucide")]
        Self::LuMailOpen,
        #[cfg(feature = "lucide")]
        Self::LuMailPlus,
        #[cfg(feature = "lucide")]
        Self::LuMailSearch,
        #[cfg(feature = "lucide")]
        Self::LuMailWarning,
        #[cfg(feature = "lucide")]
        Self::LuMailX,
        #[cfg(feature = "lucide")]
        Self::LuMailbox,
        #[cfg(feature = "lucide")]
        Self::LuMails,
        #[cfg(feature = "lucide")]
        Self::LuMap,
        #[cfg(feature = "lucide")]
        Self::LuMapMinus,
        #[cfg(feature = "lucide")]
        Self::LuMapPin,
        #[cfg(feature = "lucide")]
        Self::LuMapPinCheck,
        #[cfg(feature = "lucide")]
        Self::LuMapPinCheckInside,
        #[cfg(feature = "lucide")]
        Self::LuMapPinHouse,
        #[cfg(feature = "lucide")]
        Self::LuMapPinMinus,
        #[cfg(feature = "lucide")]
        Self::LuMapPinMinusInside,
        #[cfg(feature = "lucide")]
        Self::LuMapPinOff,
        #[cfg(feature = "lucide")]
        Self::LuMapPinPen,
        #[cfg(feature = "lucide")]
        Self::LuMapPinPlus,
        #[cfg(feature = "lucide")]
        Self::LuMapPinPlusInside,
        #[cfg(feature = "lucide")]
        Self::LuMapPinSearch,
        #[cfg(feature = "lucide")]
        Self::LuMapPinX,
        #[cfg(feature = "lucide")]
        Self::LuMapPinXInside,
        #[cfg(feature = "lucide")]
        Self::LuMapPinned,
        #[cfg(feature = "lucide")]
        Self::LuMapPlus,
        #[cfg(feature = "lucide")]
        Self::LuMars,
        #[cfg(feature = "lucide")]
        Self::LuMaximize,
        #[cfg(feature = "lucide")]
        Self::LuMaximize2,
        #[cfg(feature = "lucide")]
        Self::LuMedal,
        #[cfg(feature = "lucide")]
        Self::LuMegaphone,
        #[cfg(feature = "lucide")]
        Self::LuMemoryStick,
        #[cfg(feature = "lucide")]
        Self::LuMenu,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircle,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleCheck,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleCode,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleDashed,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleDashedCheck,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleHeart,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleMore,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleOff,
        #[cfg(feature = "lucide")]
        Self::LuMessageCirclePlus,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleQuestionMark,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleReply,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleWarning,
        #[cfg(feature = "lucide")]
        Self::LuMessageCircleX,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquare,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareCheck,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareCode,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareDashed,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareDiff,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareDot,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareHeart,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareLock,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareMore,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareOff,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquarePlus,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareQuote,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareReply,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareShare,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareText,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareWarning,
        #[cfg(feature = "lucide")]
        Self::LuMessageSquareX,
        #[cfg(feature = "lucide")]
        Self::LuMessagesCircle,
        #[cfg(feature = "lucide")]
        Self::LuMessagesSquare,
        #[cfg(feature = "lucide")]
        Self::LuMic,
        #[cfg(feature = "lucide")]
        Self::LuMicAudioLines,
        #[cfg(feature = "lucide")]
        Self::LuMicOff,
        #[cfg(feature = "lucide")]
        Self::LuMicSignal,
        #[cfg(feature = "lucide")]
        Self::LuMicVocal,
        #[cfg(feature = "lucide")]
        Self::LuMicrochip,
        #[cfg(feature = "lucide")]
        Self::LuMilestone,
        #[cfg(feature = "lucide")]
        Self::LuMinimize,
        #[cfg(feature = "lucide")]
        Self::LuMinimize2,
        #[cfg(feature = "lucide")]
        Self::LuMinus,
        #[cfg(feature = "lucide")]
        Self::LuMonitor,
        #[cfg(feature = "lucide")]
        Self::LuMonitorCheck,
        #[cfg(feature = "lucide")]
        Self::LuMonitorCloud,
        #[cfg(feature = "lucide")]
        Self::LuMonitorCog,
        #[cfg(feature = "lucide")]
        Self::LuMonitorDot,
        #[cfg(feature = "lucide")]
        Self::LuMonitorDown,
        #[cfg(feature = "lucide")]
        Self::LuMonitorOff,
        #[cfg(feature = "lucide")]
        Self::LuMonitorPause,
        #[cfg(feature = "lucide")]
        Self::LuMonitorPc,
        #[cfg(feature = "lucide")]
        Self::LuMonitorPlay,
        #[cfg(feature = "lucide")]
        Self::LuMonitorSmartphone,
        #[cfg(feature = "lucide")]
        Self::LuMonitorSpeaker,
        #[cfg(feature = "lucide")]
        Self::LuMonitorStop,
        #[cfg(feature = "lucide")]
        Self::LuMonitorUp,
        #[cfg(feature = "lucide")]
        Self::LuMonitorX,
        #[cfg(feature = "lucide")]
        Self::LuMoon,
        #[cfg(feature = "lucide")]
        Self::LuMoonStar,
        #[cfg(feature = "lucide")]
        Self::LuMountain,
        #[cfg(feature = "lucide")]
        Self::LuMouse,
        #[cfg(feature = "lucide")]
        Self::LuMousePointer,
        #[cfg(feature = "lucide")]
        Self::LuMousePointerClick,
        #[cfg(feature = "lucide")]
        Self::LuMove,
        #[cfg(feature = "lucide")]
        Self::LuMoveDiagonal,
        #[cfg(feature = "lucide")]
        Self::LuMoveDiagonal2,
        #[cfg(feature = "lucide")]
        Self::LuMoveDown,
        #[cfg(feature = "lucide")]
        Self::LuMoveDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuMoveDownRight,
        #[cfg(feature = "lucide")]
        Self::LuMoveHorizontal,
        #[cfg(feature = "lucide")]
        Self::LuMoveLeft,
        #[cfg(feature = "lucide")]
        Self::LuMoveRight,
        #[cfg(feature = "lucide")]
        Self::LuMoveUp,
        #[cfg(feature = "lucide")]
        Self::LuMoveUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuMoveUpRight,
        #[cfg(feature = "lucide")]
        Self::LuMoveVertical,
        #[cfg(feature = "lucide")]
        Self::LuMusic,
        #[cfg(feature = "lucide")]
        Self::LuMusic2,
        #[cfg(feature = "lucide")]
        Self::LuMusic3,
        #[cfg(feature = "lucide")]
        Self::LuMusic4,
        #[cfg(feature = "lucide")]
        Self::LuNavigation,
        #[cfg(feature = "lucide")]
        Self::LuNavigation2,
        #[cfg(feature = "lucide")]
        Self::LuNetwork,
        #[cfg(feature = "lucide")]
        Self::LuNfc,
        #[cfg(feature = "lucide")]
        Self::LuNotebookPen,
        #[cfg(feature = "lucide")]
        Self::LuOctagon,
        #[cfg(feature = "lucide")]
        Self::LuOctagonAlert,
        #[cfg(feature = "lucide")]
        Self::LuOctagonMinus,
        #[cfg(feature = "lucide")]
        Self::LuOctagonPause,
        #[cfg(feature = "lucide")]
        Self::LuOctagonX,
        #[cfg(feature = "lucide")]
        Self::LuOrbit,
        #[cfg(feature = "lucide")]
        Self::LuPackage,
        #[cfg(feature = "lucide")]
        Self::LuPackageCheck,
        #[cfg(feature = "lucide")]
        Self::LuPackageOpen,
        #[cfg(feature = "lucide")]
        Self::LuPackagePlus,
        #[cfg(feature = "lucide")]
        Self::LuPackageSearch,
        #[cfg(feature = "lucide")]
        Self::LuPackageX,
        #[cfg(feature = "lucide")]
        Self::LuPaintBucket,
        #[cfg(feature = "lucide")]
        Self::LuPaintbrush,
        #[cfg(feature = "lucide")]
        Self::LuPalette,
        #[cfg(feature = "lucide")]
        Self::LuPanelBottom,
        #[cfg(feature = "lucide")]
        Self::LuPanelBottomClose,
        #[cfg(feature = "lucide")]
        Self::LuPanelBottomDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelBottomOpen,
        #[cfg(feature = "lucide")]
        Self::LuPanelLeft,
        #[cfg(feature = "lucide")]
        Self::LuPanelLeftClose,
        #[cfg(feature = "lucide")]
        Self::LuPanelLeftDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelLeftOpen,
        #[cfg(feature = "lucide")]
        Self::LuPanelLeftRightDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelRight,
        #[cfg(feature = "lucide")]
        Self::LuPanelRightClose,
        #[cfg(feature = "lucide")]
        Self::LuPanelRightDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelRightOpen,
        #[cfg(feature = "lucide")]
        Self::LuPanelTop,
        #[cfg(feature = "lucide")]
        Self::LuPanelTopBottomDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelTopClose,
        #[cfg(feature = "lucide")]
        Self::LuPanelTopDashed,
        #[cfg(feature = "lucide")]
        Self::LuPanelTopOpen,
        #[cfg(feature = "lucide")]
        Self::LuPaperclip,
        #[cfg(feature = "lucide")]
        Self::LuPartyPopper,
        #[cfg(feature = "lucide")]
        Self::LuPause,
        #[cfg(feature = "lucide")]
        Self::LuPawPrint,
        #[cfg(feature = "lucide")]
        Self::LuPenTool,
        #[cfg(feature = "lucide")]
        Self::LuPencil,
        #[cfg(feature = "lucide")]
        Self::LuPentagon,
        #[cfg(feature = "lucide")]
        Self::LuPercent,
        #[cfg(feature = "lucide")]
        Self::LuPhilippinePeso,
        #[cfg(feature = "lucide")]
        Self::LuPhone,
        #[cfg(feature = "lucide")]
        Self::LuPhoneCall,
        #[cfg(feature = "lucide")]
        Self::LuPhoneForwarded,
        #[cfg(feature = "lucide")]
        Self::LuPhoneIncoming,
        #[cfg(feature = "lucide")]
        Self::LuPhoneMissed,
        #[cfg(feature = "lucide")]
        Self::LuPhoneOff,
        #[cfg(feature = "lucide")]
        Self::LuPiano,
        #[cfg(feature = "lucide")]
        Self::LuPictureInPicture,
        #[cfg(feature = "lucide")]
        Self::LuPiggyBank,
        #[cfg(feature = "lucide")]
        Self::LuPilcrow,
        #[cfg(feature = "lucide")]
        Self::LuPilcrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuPilcrowRight,
        #[cfg(feature = "lucide")]
        Self::LuPill,
        #[cfg(feature = "lucide")]
        Self::LuPin,
        #[cfg(feature = "lucide")]
        Self::LuPinOff,
        #[cfg(feature = "lucide")]
        Self::LuPipette,
        #[cfg(feature = "lucide")]
        Self::LuPlane,
        #[cfg(feature = "lucide")]
        Self::LuPlay,
        #[cfg(feature = "lucide")]
        Self::LuPlayOff,
        #[cfg(feature = "lucide")]
        Self::LuPlug,
        #[cfg(feature = "lucide")]
        Self::LuPlug2,
        #[cfg(feature = "lucide")]
        Self::LuPlugZap,
        #[cfg(feature = "lucide")]
        Self::LuPlus,
        #[cfg(feature = "lucide")]
        Self::LuPodcast,
        #[cfg(feature = "lucide")]
        Self::LuPoundSterling,
        #[cfg(feature = "lucide")]
        Self::LuPower,
        #[cfg(feature = "lucide")]
        Self::LuPowerOff,
        #[cfg(feature = "lucide")]
        Self::LuPresentation,
        #[cfg(feature = "lucide")]
        Self::LuPrinter,
        #[cfg(feature = "lucide")]
        Self::LuPuzzle,
        #[cfg(feature = "lucide")]
        Self::LuQrCode,
        #[cfg(feature = "lucide")]
        Self::LuQuote,
        #[cfg(feature = "lucide")]
        Self::LuRabbit,
        #[cfg(feature = "lucide")]
        Self::LuRadar,
        #[cfg(feature = "lucide")]
        Self::LuRadio,
        #[cfg(feature = "lucide")]
        Self::LuRadioOff,
        #[cfg(feature = "lucide")]
        Self::LuRadioReceiver,
        #[cfg(feature = "lucide")]
        Self::LuRainbow,
        #[cfg(feature = "lucide")]
        Self::LuReceipt,
        #[cfg(feature = "lucide")]
        Self::LuReceiptText,
        #[cfg(feature = "lucide")]
        Self::LuRecycle,
        #[cfg(feature = "lucide")]
        Self::LuRedo,
        #[cfg(feature = "lucide")]
        Self::LuRefreshCcw,
        #[cfg(feature = "lucide")]
        Self::LuRefreshCcwDot,
        #[cfg(feature = "lucide")]
        Self::LuRefreshCw,
        #[cfg(feature = "lucide")]
        Self::LuRefreshCwOff,
        #[cfg(feature = "lucide")]
        Self::LuRegex,
        #[cfg(feature = "lucide")]
        Self::LuRemoveFormatting,
        #[cfg(feature = "lucide")]
        Self::LuRepeat,
        #[cfg(feature = "lucide")]
        Self::LuRepeat1,
        #[cfg(feature = "lucide")]
        Self::LuRepeat2,
        #[cfg(feature = "lucide")]
        Self::LuReply,
        #[cfg(feature = "lucide")]
        Self::LuReplyAll,
        #[cfg(feature = "lucide")]
        Self::LuRewind,
        #[cfg(feature = "lucide")]
        Self::LuRocket,
        #[cfg(feature = "lucide")]
        Self::LuRotateCcw,
        #[cfg(feature = "lucide")]
        Self::LuRotateCw,
        #[cfg(feature = "lucide")]
        Self::LuRoute,
        #[cfg(feature = "lucide")]
        Self::LuRouteOff,
        #[cfg(feature = "lucide")]
        Self::LuRouter,
        #[cfg(feature = "lucide")]
        Self::LuRows2,
        #[cfg(feature = "lucide")]
        Self::LuRows3,
        #[cfg(feature = "lucide")]
        Self::LuRows4,
        #[cfg(feature = "lucide")]
        Self::LuRss,
        #[cfg(feature = "lucide")]
        Self::LuRuler,
        #[cfg(feature = "lucide")]
        Self::LuRussianRuble,
        #[cfg(feature = "lucide")]
        Self::LuSaudiRiyal,
        #[cfg(feature = "lucide")]
        Self::LuSave,
        #[cfg(feature = "lucide")]
        Self::LuScan,
        #[cfg(feature = "lucide")]
        Self::LuScanLine,
        #[cfg(feature = "lucide")]
        Self::LuScanQrCode,
        #[cfg(feature = "lucide")]
        Self::LuSchool,
        #[cfg(feature = "lucide")]
        Self::LuScissors,
        #[cfg(feature = "lucide")]
        Self::LuScreenShare,
        #[cfg(feature = "lucide")]
        Self::LuScrollText,
        #[cfg(feature = "lucide")]
        Self::LuSearch,
        #[cfg(feature = "lucide")]
        Self::LuSearchX,
        #[cfg(feature = "lucide")]
        Self::LuSend,
        #[cfg(feature = "lucide")]
        Self::LuSendHorizontal,
        #[cfg(feature = "lucide")]
        Self::LuServer,
        #[cfg(feature = "lucide")]
        Self::LuServerCog,
        #[cfg(feature = "lucide")]
        Self::LuServerCrash,
        #[cfg(feature = "lucide")]
        Self::LuServerOff,
        #[cfg(feature = "lucide")]
        Self::LuServerPlus,
        #[cfg(feature = "lucide")]
        Self::LuSettings,
        #[cfg(feature = "lucide")]
        Self::LuShapes,
        #[cfg(feature = "lucide")]
        Self::LuShare,
        #[cfg(feature = "lucide")]
        Self::LuShield,
        #[cfg(feature = "lucide")]
        Self::LuShieldAlert,
        #[cfg(feature = "lucide")]
        Self::LuShieldBan,
        #[cfg(feature = "lucide")]
        Self::LuShieldCheck,
        #[cfg(feature = "lucide")]
        Self::LuShieldCog,
        #[cfg(feature = "lucide")]
        Self::LuShieldCogCorner,
        #[cfg(feature = "lucide")]
        Self::LuShieldEllipsis,
        #[cfg(feature = "lucide")]
        Self::LuShieldHalf,
        #[cfg(feature = "lucide")]
        Self::LuShieldKeyhole,
        #[cfg(feature = "lucide")]
        Self::LuShieldLock,
        #[cfg(feature = "lucide")]
        Self::LuShieldMinus,
        #[cfg(feature = "lucide")]
        Self::LuShieldOff,
        #[cfg(feature = "lucide")]
        Self::LuShieldPlus,
        #[cfg(feature = "lucide")]
        Self::LuShieldQuestionMark,
        #[cfg(feature = "lucide")]
        Self::LuShieldUser,
        #[cfg(feature = "lucide")]
        Self::LuShieldX,
        #[cfg(feature = "lucide")]
        Self::LuShoppingBag,
        #[cfg(feature = "lucide")]
        Self::LuShoppingBasket,
        #[cfg(feature = "lucide")]
        Self::LuShoppingCart,
        #[cfg(feature = "lucide")]
        Self::LuShoppingCartMinus,
        #[cfg(feature = "lucide")]
        Self::LuShoppingCartPlus,
        #[cfg(feature = "lucide")]
        Self::LuShrink,
        #[cfg(feature = "lucide")]
        Self::LuShuffle,
        #[cfg(feature = "lucide")]
        Self::LuSigma,
        #[cfg(feature = "lucide")]
        Self::LuSignal,
        #[cfg(feature = "lucide")]
        Self::LuSignalHigh,
        #[cfg(feature = "lucide")]
        Self::LuSignalLow,
        #[cfg(feature = "lucide")]
        Self::LuSignalMedium,
        #[cfg(feature = "lucide")]
        Self::LuSignalZero,
        #[cfg(feature = "lucide")]
        Self::LuSignature,
        #[cfg(feature = "lucide")]
        Self::LuSignpost,
        #[cfg(feature = "lucide")]
        Self::LuSignpostBig,
        #[cfg(feature = "lucide")]
        Self::LuSiren,
        #[cfg(feature = "lucide")]
        Self::LuSkipBack,
        #[cfg(feature = "lucide")]
        Self::LuSkipForward,
        #[cfg(feature = "lucide")]
        Self::LuSlidersHorizontal,
        #[cfg(feature = "lucide")]
        Self::LuSmartphone,
        #[cfg(feature = "lucide")]
        Self::LuSmartphoneCharging,
        #[cfg(feature = "lucide")]
        Self::LuSmartphoneNfc,
        #[cfg(feature = "lucide")]
        Self::LuSnowflake,
        #[cfg(feature = "lucide")]
        Self::LuSparkles,
        #[cfg(feature = "lucide")]
        Self::LuSpeaker,
        #[cfg(feature = "lucide")]
        Self::LuSpellCheck,
        #[cfg(feature = "lucide")]
        Self::LuSprayCan,
        #[cfg(feature = "lucide")]
        Self::LuSprout,
        #[cfg(feature = "lucide")]
        Self::LuSquare,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowDown,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowDownRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowOutDownLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowOutDownRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowOutUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowOutUpRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowRightEnter,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowRightExit,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowUp,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowUpLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareArrowUpRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareCheck,
        #[cfg(feature = "lucide")]
        Self::LuSquareCheckBig,
        #[cfg(feature = "lucide")]
        Self::LuSquareChevronDown,
        #[cfg(feature = "lucide")]
        Self::LuSquareChevronLeft,
        #[cfg(feature = "lucide")]
        Self::LuSquareChevronRight,
        #[cfg(feature = "lucide")]
        Self::LuSquareChevronUp,
        #[cfg(feature = "lucide")]
        Self::LuSquareCode,
        #[cfg(feature = "lucide")]
        Self::LuSquareDashed,
        #[cfg(feature = "lucide")]
        Self::LuSquareDot,
        #[cfg(feature = "lucide")]
        Self::LuSquareMinus,
        #[cfg(feature = "lucide")]
        Self::LuSquarePause,
        #[cfg(feature = "lucide")]
        Self::LuSquarePen,
        #[cfg(feature = "lucide")]
        Self::LuSquarePlay,
        #[cfg(feature = "lucide")]
        Self::LuSquarePlus,
        #[cfg(feature = "lucide")]
        Self::LuSquareSlash,
        #[cfg(feature = "lucide")]
        Self::LuSquareStop,
        #[cfg(feature = "lucide")]
        Self::LuSquareTerminal,
        #[cfg(feature = "lucide")]
        Self::LuSquareUser,
        #[cfg(feature = "lucide")]
        Self::LuSquareUserRound,
        #[cfg(feature = "lucide")]
        Self::LuSquareX,
        #[cfg(feature = "lucide")]
        Self::LuStamp,
        #[cfg(feature = "lucide")]
        Self::LuStar,
        #[cfg(feature = "lucide")]
        Self::LuStarCheck,
        #[cfg(feature = "lucide")]
        Self::LuStarHalf,
        #[cfg(feature = "lucide")]
        Self::LuStarMinus,
        #[cfg(feature = "lucide")]
        Self::LuStarOff,
        #[cfg(feature = "lucide")]
        Self::LuStarPlus,
        #[cfg(feature = "lucide")]
        Self::LuStarX,
        #[cfg(feature = "lucide")]
        Self::LuStepBack,
        #[cfg(feature = "lucide")]
        Self::LuStepForward,
        #[cfg(feature = "lucide")]
        Self::LuStethoscope,
        #[cfg(feature = "lucide")]
        Self::LuStickyNote,
        #[cfg(feature = "lucide")]
        Self::LuStore,
        #[cfg(feature = "lucide")]
        Self::LuStrikethrough,
        #[cfg(feature = "lucide")]
        Self::LuSubscript,
        #[cfg(feature = "lucide")]
        Self::LuSun,
        #[cfg(feature = "lucide")]
        Self::LuSunDim,
        #[cfg(feature = "lucide")]
        Self::LuSunMedium,
        #[cfg(feature = "lucide")]
        Self::LuSunMoon,
        #[cfg(feature = "lucide")]
        Self::LuSunSnow,
        #[cfg(feature = "lucide")]
        Self::LuSunrise,
        #[cfg(feature = "lucide")]
        Self::LuSunset,
        #[cfg(feature = "lucide")]
        Self::LuSuperscript,
        #[cfg(feature = "lucide")]
        Self::LuSwissFranc,
        #[cfg(feature = "lucide")]
        Self::LuSwords,
        #[cfg(feature = "lucide")]
        Self::LuTable,
        #[cfg(feature = "lucide")]
        Self::LuTablet,
        #[cfg(feature = "lucide")]
        Self::LuTag,
        #[cfg(feature = "lucide")]
        Self::LuTagPlus,
        #[cfg(feature = "lucide")]
        Self::LuTagX,
        #[cfg(feature = "lucide")]
        Self::LuTags,
        #[cfg(feature = "lucide")]
        Self::LuTarget,
        #[cfg(feature = "lucide")]
        Self::LuTelescope,
        #[cfg(feature = "lucide")]
        Self::LuTent,
        #[cfg(feature = "lucide")]
        Self::LuTerminal,
        #[cfg(feature = "lucide")]
        Self::LuTextCursor,
        #[cfg(feature = "lucide")]
        Self::LuTextInitial,
        #[cfg(feature = "lucide")]
        Self::LuTextQuote,
        #[cfg(feature = "lucide")]
        Self::LuTextSearch,
        #[cfg(feature = "lucide")]
        Self::LuThermometer,
        #[cfg(feature = "lucide")]
        Self::LuThermometerSun,
        #[cfg(feature = "lucide")]
        Self::LuThumbsDown,
        #[cfg(feature = "lucide")]
        Self::LuThumbsUp,
        #[cfg(feature = "lucide")]
        Self::LuTicket,
        #[cfg(feature = "lucide")]
        Self::LuTicketCheck,
        #[cfg(feature = "lucide")]
        Self::LuTicketMinus,
        #[cfg(feature = "lucide")]
        Self::LuTicketPercent,
        #[cfg(feature = "lucide")]
        Self::LuTicketPlus,
        #[cfg(feature = "lucide")]
        Self::LuTicketSlash,
        #[cfg(feature = "lucide")]
        Self::LuTicketX,
        #[cfg(feature = "lucide")]
        Self::LuTimer,
        #[cfg(feature = "lucide")]
        Self::LuTimerOff,
        #[cfg(feature = "lucide")]
        Self::LuTimerReset,
        #[cfg(feature = "lucide")]
        Self::LuToggleLeft,
        #[cfg(feature = "lucide")]
        Self::LuToggleRight,
        #[cfg(feature = "lucide")]
        Self::LuTornado,
        #[cfg(feature = "lucide")]
        Self::LuTrafficCone,
        #[cfg(feature = "lucide")]
        Self::LuTrash,
        #[cfg(feature = "lucide")]
        Self::LuTrash2,
        #[cfg(feature = "lucide")]
        Self::LuTrendingDown,
        #[cfg(feature = "lucide")]
        Self::LuTrendingUp,
        #[cfg(feature = "lucide")]
        Self::LuTrendingUpDown,
        #[cfg(feature = "lucide")]
        Self::LuTriangle,
        #[cfg(feature = "lucide")]
        Self::LuTriangleAlert,
        #[cfg(feature = "lucide")]
        Self::LuTriangleDashed,
        #[cfg(feature = "lucide")]
        Self::LuTriangleRight,
        #[cfg(feature = "lucide")]
        Self::LuTrophy,
        #[cfg(feature = "lucide")]
        Self::LuTruck,
        #[cfg(feature = "lucide")]
        Self::LuTurkishLira,
        #[cfg(feature = "lucide")]
        Self::LuTv,
        #[cfg(feature = "lucide")]
        Self::LuTvMinimal,
        #[cfg(feature = "lucide")]
        Self::LuTwitter,
        #[cfg(feature = "lucide")]
        Self::LuType,
        #[cfg(feature = "lucide")]
        Self::LuUmbrella,
        #[cfg(feature = "lucide")]
        Self::LuUnderline,
        #[cfg(feature = "lucide")]
        Self::LuUndo,
        #[cfg(feature = "lucide")]
        Self::LuUnfoldVertical,
        #[cfg(feature = "lucide")]
        Self::LuUniversity,
        #[cfg(feature = "lucide")]
        Self::LuUnlink,
        #[cfg(feature = "lucide")]
        Self::LuUpload,
        #[cfg(feature = "lucide")]
        Self::LuUsb,
        #[cfg(feature = "lucide")]
        Self::LuUser,
        #[cfg(feature = "lucide")]
        Self::LuUserCheck,
        #[cfg(feature = "lucide")]
        Self::LuUserCog,
        #[cfg(feature = "lucide")]
        Self::LuUserGroup,
        #[cfg(feature = "lucide")]
        Self::LuUserKey,
        #[cfg(feature = "lucide")]
        Self::LuUserLock,
        #[cfg(feature = "lucide")]
        Self::LuUserMinus,
        #[cfg(feature = "lucide")]
        Self::LuUserPen,
        #[cfg(feature = "lucide")]
        Self::LuUserPlus,
        #[cfg(feature = "lucide")]
        Self::LuUserRound,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundArrowLeft,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundCheck,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundCog,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundGroup,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundKey,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundMinus,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundPen,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundPlus,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundSearch,
        #[cfg(feature = "lucide")]
        Self::LuUserRoundX,
        #[cfg(feature = "lucide")]
        Self::LuUserSearch,
        #[cfg(feature = "lucide")]
        Self::LuUserShield,
        #[cfg(feature = "lucide")]
        Self::LuUserStar,
        #[cfg(feature = "lucide")]
        Self::LuUserX,
        #[cfg(feature = "lucide")]
        Self::LuUsers,
        #[cfg(feature = "lucide")]
        Self::LuUsersRound,
        #[cfg(feature = "lucide")]
        Self::LuUtensils,
        #[cfg(feature = "lucide")]
        Self::LuVariable,
        #[cfg(feature = "lucide")]
        Self::LuVault,
        #[cfg(feature = "lucide")]
        Self::LuVenus,
        #[cfg(feature = "lucide")]
        Self::LuVideo,
        #[cfg(feature = "lucide")]
        Self::LuVideoOff,
        #[cfg(feature = "lucide")]
        Self::LuVolume,
        #[cfg(feature = "lucide")]
        Self::LuVolume1,
        #[cfg(feature = "lucide")]
        Self::LuVolume2,
        #[cfg(feature = "lucide")]
        Self::LuVolumeOff,
        #[cfg(feature = "lucide")]
        Self::LuVolumeX,
        #[cfg(feature = "lucide")]
        Self::LuWallet,
        #[cfg(feature = "lucide")]
        Self::LuWalletCards,
        #[cfg(feature = "lucide")]
        Self::LuWalletMinimal,
        #[cfg(feature = "lucide")]
        Self::LuWandSparkles,
        #[cfg(feature = "lucide")]
        Self::LuWarehouse,
        #[cfg(feature = "lucide")]
        Self::LuWatch,
        #[cfg(feature = "lucide")]
        Self::LuWaypoints,
        #[cfg(feature = "lucide")]
        Self::LuWebcam,
        #[cfg(feature = "lucide")]
        Self::LuWebcamOff,
        #[cfg(feature = "lucide")]
        Self::LuWebhook,
        #[cfg(feature = "lucide")]
        Self::LuWebhookOff,
        #[cfg(feature = "lucide")]
        Self::LuWifi,
        #[cfg(feature = "lucide")]
        Self::LuWifiCog,
        #[cfg(feature = "lucide")]
        Self::LuWifiHigh,
        #[cfg(feature = "lucide")]
        Self::LuWifiLow,
        #[cfg(feature = "lucide")]
        Self::LuWifiOff,
        #[cfg(feature = "lucide")]
        Self::LuWifiPen,
        #[cfg(feature = "lucide")]
        Self::LuWifiSync,
        #[cfg(feature = "lucide")]
        Self::LuWifiZero,
        #[cfg(feature = "lucide")]
        Self::LuWind,
        #[cfg(feature = "lucide")]
        Self::LuWorkflow,
        #[cfg(feature = "lucide")]
        Self::LuWrapText,
        #[cfg(feature = "lucide")]
        Self::LuWrench,
        #[cfg(feature = "lucide")]
        Self::LuX,
        #[cfg(feature = "lucide")]
        Self::LuZap,
        #[cfg(feature = "lucide")]
        Self::LuZoomIn,
        #[cfg(feature = "lucide")]
        Self::LuZoomOut,
        #[cfg(feature = "huge")]
        Self::HuActivity,
        #[cfg(feature = "huge")]
        Self::HuAdd01,
        #[cfg(feature = "huge")]
        Self::HuAddCircle,
        #[cfg(feature = "huge")]
        Self::HuAddSquare,
        #[cfg(feature = "huge")]
        Self::HuAlert02,
        #[cfg(feature = "huge")]
        Self::HuAlertCircle,
        #[cfg(feature = "huge")]
        Self::HuAlertDiamond,
        #[cfg(feature = "huge")]
        Self::HuAlertSquare,
        #[cfg(feature = "huge")]
        Self::HuAnalytics01,
        #[cfg(feature = "huge")]
        Self::HuAnalyticsDown,
        #[cfg(feature = "huge")]
        Self::HuAnalyticsUp,
        #[cfg(feature = "huge")]
        Self::HuAngry,
        #[cfg(feature = "huge")]
        Self::HuApi,
        #[cfg(feature = "huge")]
        Self::HuApple,
        #[cfg(feature = "huge")]
        Self::HuApple01,
        #[cfg(feature = "huge")]
        Self::HuAppleFinder,
        #[cfg(feature = "huge")]
        Self::HuAppleIntelligence,
        #[cfg(feature = "huge")]
        Self::HuAppleMusic,
        #[cfg(feature = "huge")]
        Self::HuAppleNews,
        #[cfg(feature = "huge")]
        Self::HuAppleReminder,
        #[cfg(feature = "huge")]
        Self::HuAppleStocks,
        #[cfg(feature = "huge")]
        Self::HuAppleVisionPro,
        #[cfg(feature = "huge")]
        Self::HuArrowAllDirection,
        #[cfg(feature = "huge")]
        Self::HuArrowDown02,
        #[cfg(feature = "huge")]
        Self::HuArrowDownDouble,
        #[cfg(feature = "huge")]
        Self::HuArrowDownLeft01,
        #[cfg(feature = "huge")]
        Self::HuArrowDownRight01,
        #[cfg(feature = "huge")]
        Self::HuArrowDownToLine,
        #[cfg(feature = "huge")]
        Self::HuArrowLeft02,
        #[cfg(feature = "huge")]
        Self::HuArrowLeftDouble,
        #[cfg(feature = "huge")]
        Self::HuArrowLeftRight,
        #[cfg(feature = "huge")]
        Self::HuArrowLeftToLine,
        #[cfg(feature = "huge")]
        Self::HuArrowRight02,
        #[cfg(feature = "huge")]
        Self::HuArrowRightDouble,
        #[cfg(feature = "huge")]
        Self::HuArrowUp02,
        #[cfg(feature = "huge")]
        Self::HuArrowUpDouble,
        #[cfg(feature = "huge")]
        Self::HuArrowUpDown,
        #[cfg(feature = "huge")]
        Self::HuArrowUpLeft01,
        #[cfg(feature = "huge")]
        Self::HuArrowUpRight01,
        #[cfg(feature = "huge")]
        Self::HuArrowUpToLine,
        #[cfg(feature = "huge")]
        Self::HuAttachment01,
        #[cfg(feature = "huge")]
        Self::HuAward01,
        #[cfg(feature = "huge")]
        Self::HuBackward01,
        #[cfg(feature = "huge")]
        Self::HuBadgeAlert,
        #[cfg(feature = "huge")]
        Self::HuBadgeCheck,
        #[cfg(feature = "huge")]
        Self::HuBadgeInfo,
        #[cfg(feature = "huge")]
        Self::HuBadgeMinus,
        #[cfg(feature = "huge")]
        Self::HuBadgePlus,
        #[cfg(feature = "huge")]
        Self::HuBadgeQuestionMark,
        #[cfg(feature = "huge")]
        Self::HuBadgeX,
        #[cfg(feature = "huge")]
        Self::HuBank,
        #[cfg(feature = "huge")]
        Self::HuBarcode,
        #[cfg(feature = "huge")]
        Self::HuBehance02,
        #[cfg(feature = "huge")]
        Self::HuBellDot,
        #[cfg(feature = "huge")]
        Self::HuBellMinus,
        #[cfg(feature = "huge")]
        Self::HuBellPlus,
        #[cfg(feature = "huge")]
        Self::HuBellRing,
        #[cfg(feature = "huge")]
        Self::HuBlocks,
        #[cfg(feature = "huge")]
        Self::HuBlogger,
        #[cfg(feature = "huge")]
        Self::HuBluesky,
        #[cfg(feature = "huge")]
        Self::HuBook01,
        #[cfg(feature = "huge")]
        Self::HuBookOpen01,
        #[cfg(feature = "huge")]
        Self::HuBookmark,
        #[cfg(feature = "huge")]
        Self::HuBookmarkCheck,
        #[cfg(feature = "huge")]
        Self::HuBookmarkMinus,
        #[cfg(feature = "huge")]
        Self::HuBookmarkRemove,
        #[cfg(feature = "huge")]
        Self::HuBot,
        #[cfg(feature = "huge")]
        Self::HuBotOff,
        #[cfg(feature = "huge")]
        Self::HuBraces,
        #[cfg(feature = "huge")]
        Self::HuBriefcase01,
        #[cfg(feature = "huge")]
        Self::HuBrowser,
        #[cfg(feature = "huge")]
        Self::HuBug01,
        #[cfg(feature = "huge")]
        Self::HuBuilding01,
        #[cfg(feature = "huge")]
        Self::HuCalculator,
        #[cfg(feature = "huge")]
        Self::HuCalendar01,
        #[cfg(feature = "huge")]
        Self::HuCalendarAdd01,
        #[cfg(feature = "huge")]
        Self::HuCalendarCheck01,
        #[cfg(feature = "huge")]
        Self::HuCalendarMinus01,
        #[cfg(feature = "huge")]
        Self::HuCalendarOff,
        #[cfg(feature = "huge")]
        Self::HuCalendarRemove01,
        #[cfg(feature = "huge")]
        Self::HuCamera01,
        #[cfg(feature = "huge")]
        Self::HuCameraOff01,
        #[cfg(feature = "huge")]
        Self::HuCancel01,
        #[cfg(feature = "huge")]
        Self::HuCancelCircle,
        #[cfg(feature = "huge")]
        Self::HuCancelSquare,
        #[cfg(feature = "huge")]
        Self::HuChartLine,
        #[cfg(feature = "huge")]
        Self::HuChat01,
        #[cfg(feature = "huge")]
        Self::HuChatGpt,
        #[cfg(feature = "huge")]
        Self::HuCheck,
        #[cfg(feature = "huge")]
        Self::HuCheckCheck,
        #[cfg(feature = "huge")]
        Self::HuCheckList,
        #[cfg(feature = "huge")]
        Self::HuCheckmarkCircle01,
        #[cfg(feature = "huge")]
        Self::HuCheckmarkSquare01,
        #[cfg(feature = "huge")]
        Self::HuChevronDown,
        #[cfg(feature = "huge")]
        Self::HuChevronLeft,
        #[cfg(feature = "huge")]
        Self::HuChevronRight,
        #[cfg(feature = "huge")]
        Self::HuChevronUp,
        #[cfg(feature = "huge")]
        Self::HuClaude,
        #[cfg(feature = "huge")]
        Self::HuClock01,
        #[cfg(feature = "huge")]
        Self::HuCode,
        #[cfg(feature = "huge")]
        Self::HuCodeXml,
        #[cfg(feature = "huge")]
        Self::HuCoffee01,
        #[cfg(feature = "huge")]
        Self::HuCoffee02,
        #[cfg(feature = "huge")]
        Self::HuCoffee03,
        #[cfg(feature = "huge")]
        Self::HuCoffeeBeans,
        #[cfg(feature = "huge")]
        Self::HuCollapse,
        #[cfg(feature = "huge")]
        Self::HuCommand,
        #[cfg(feature = "huge")]
        Self::HuCommandLine,
        #[cfg(feature = "huge")]
        Self::HuCompass01,
        #[cfg(feature = "huge")]
        Self::HuCompass02,
        #[cfg(feature = "huge")]
        Self::HuComponent,
        #[cfg(feature = "huge")]
        Self::HuConfused,
        #[cfg(feature = "huge")]
        Self::HuCookie,
        #[cfg(feature = "huge")]
        Self::HuCopilot,
        #[cfg(feature = "huge")]
        Self::HuCopy,
        #[cfg(feature = "huge")]
        Self::HuCopyCheck,
        #[cfg(feature = "huge")]
        Self::HuCornerDownLeft,
        #[cfg(feature = "huge")]
        Self::HuCornerDownRight,
        #[cfg(feature = "huge")]
        Self::HuCornerLeftDown,
        #[cfg(feature = "huge")]
        Self::HuCornerLeftUp,
        #[cfg(feature = "huge")]
        Self::HuCornerRightDown,
        #[cfg(feature = "huge")]
        Self::HuCornerRightUp,
        #[cfg(feature = "huge")]
        Self::HuCornerUpLeft,
        #[cfg(feature = "huge")]
        Self::HuCornerUpRight,
        #[cfg(feature = "huge")]
        Self::HuCoupon01,
        #[cfg(feature = "huge")]
        Self::HuCpu,
        #[cfg(feature = "huge")]
        Self::HuCreditCard,
        #[cfg(feature = "huge")]
        Self::HuCursor01,
        #[cfg(feature = "huge")]
        Self::HuCursorPointer01,
        #[cfg(feature = "huge")]
        Self::HuDashboard01,
        #[cfg(feature = "huge")]
        Self::HuDashboard02,
        #[cfg(feature = "huge")]
        Self::HuDashboard03,
        #[cfg(feature = "huge")]
        Self::HuDatabase01,
        #[cfg(feature = "huge")]
        Self::HuDeepseek,
        #[cfg(feature = "huge")]
        Self::HuDelete02,
        #[cfg(feature = "huge")]
        Self::HuDeliveryBox01,
        #[cfg(feature = "huge")]
        Self::HuDeliveryTracking01,
        #[cfg(feature = "huge")]
        Self::HuDeliveryTruck01,
        #[cfg(feature = "huge")]
        Self::HuDiscord,
        #[cfg(feature = "huge")]
        Self::HuDiscountTag01,
        #[cfg(feature = "huge")]
        Self::HuDownload,
        #[cfg(feature = "huge")]
        Self::HuDribbble,
        #[cfg(feature = "huge")]
        Self::HuEdit02,
        #[cfg(feature = "huge")]
        Self::HuExpand,
        #[cfg(feature = "huge")]
        Self::HuEye,
        #[cfg(feature = "huge")]
        Self::HuEyeOff,
        #[cfg(feature = "huge")]
        Self::HuFacebook,
        #[cfg(feature = "huge")]
        Self::HuFacebook01,
        #[cfg(feature = "huge")]
        Self::HuFigma,
        #[cfg(feature = "huge")]
        Self::HuFile01,
        #[cfg(feature = "huge")]
        Self::HuFileAdd,
        #[cfg(feature = "huge")]
        Self::HuFileBlock,
        #[cfg(feature = "huge")]
        Self::HuFileCheck,
        #[cfg(feature = "huge")]
        Self::HuFileDown,
        #[cfg(feature = "huge")]
        Self::HuFileRemove,
        #[cfg(feature = "huge")]
        Self::HuFileUp,
        #[cfg(feature = "huge")]
        Self::HuFilm01,
        #[cfg(feature = "huge")]
        Self::HuFilter,
        #[cfg(feature = "huge")]
        Self::HuFilterAdd,
        #[cfg(feature = "huge")]
        Self::HuFilterRemove,
        #[cfg(feature = "huge")]
        Self::HuFingerPrint,
        #[cfg(feature = "huge")]
        Self::HuFingerPrintAdd,
        #[cfg(feature = "huge")]
        Self::HuFingerPrintCheck,
        #[cfg(feature = "huge")]
        Self::HuFingerPrintRemove,
        #[cfg(feature = "huge")]
        Self::HuFingerPrintScan,
        #[cfg(feature = "huge")]
        Self::HuFire,
        #[cfg(feature = "huge")]
        Self::HuFlag01,
        #[cfg(feature = "huge")]
        Self::HuFlagOff,
        #[cfg(feature = "huge")]
        Self::HuFlash,
        #[cfg(feature = "huge")]
        Self::HuFlashOff,
        #[cfg(feature = "huge")]
        Self::HuFolder01,
        #[cfg(feature = "huge")]
        Self::HuFolderAdd,
        #[cfg(feature = "huge")]
        Self::HuFolderCheck,
        #[cfg(feature = "huge")]
        Self::HuFolderMinus,
        #[cfg(feature = "huge")]
        Self::HuFolderOff,
        #[cfg(feature = "huge")]
        Self::HuFolderRemove,
        #[cfg(feature = "huge")]
        Self::HuForward01,
        #[cfg(feature = "huge")]
        Self::HuFullScreen,
        #[cfg(feature = "huge")]
        Self::HuGift,
        #[cfg(feature = "huge")]
        Self::HuGitBranch,
        #[cfg(feature = "huge")]
        Self::HuGitCommit,
        #[cfg(feature = "huge")]
        Self::HuGitFork,
        #[cfg(feature = "huge")]
        Self::HuGitMerge,
        #[cfg(feature = "huge")]
        Self::HuGitPullRequest,
        #[cfg(feature = "huge")]
        Self::HuGithub,
        #[cfg(feature = "huge")]
        Self::HuGlobe02,
        #[cfg(feature = "huge")]
        Self::HuGoogle,
        #[cfg(feature = "huge")]
        Self::HuGoogleDoc,
        #[cfg(feature = "huge")]
        Self::HuGoogleDrive,
        #[cfg(feature = "huge")]
        Self::HuGoogleGemini,
        #[cfg(feature = "huge")]
        Self::HuGoogleHome,
        #[cfg(feature = "huge")]
        Self::HuGoogleLens,
        #[cfg(feature = "huge")]
        Self::HuGoogleMaps,
        #[cfg(feature = "huge")]
        Self::HuGooglePhotos,
        #[cfg(feature = "huge")]
        Self::HuGoogleSheet,
        #[cfg(feature = "huge")]
        Self::HuGridView,
        #[cfg(feature = "huge")]
        Self::HuGrok,
        #[cfg(feature = "huge")]
        Self::HuGrok02,
        #[cfg(feature = "huge")]
        Self::HuHandshake,
        #[cfg(feature = "huge")]
        Self::HuHeadphoneOff,
        #[cfg(feature = "huge")]
        Self::HuHeadphones,
        #[cfg(feature = "huge")]
        Self::HuHeart,
        #[cfg(feature = "huge")]
        Self::HuHeartAdd,
        #[cfg(feature = "huge")]
        Self::HuHeartCheck,
        #[cfg(feature = "huge")]
        Self::HuHeartMinus,
        #[cfg(feature = "huge")]
        Self::HuHeartOff,
        #[cfg(feature = "huge")]
        Self::HuHeartRemove,
        #[cfg(feature = "huge")]
        Self::HuHelpCircle,
        #[cfg(feature = "huge")]
        Self::HuHelpSquare,
        #[cfg(feature = "huge")]
        Self::HuHome01,
        #[cfg(feature = "huge")]
        Self::HuHome02,
        #[cfg(feature = "huge")]
        Self::HuHourglass,
        #[cfg(feature = "huge")]
        Self::HuHourglassOff,
        #[cfg(feature = "huge")]
        Self::HuId,
        #[cfg(feature = "huge")]
        Self::HuIdVerified,
        #[cfg(feature = "huge")]
        Self::HuIdea01,
        #[cfg(feature = "huge")]
        Self::HuImage01,
        #[cfg(feature = "huge")]
        Self::HuImageAdd01,
        #[cfg(feature = "huge")]
        Self::HuImageOff,
        #[cfg(feature = "huge")]
        Self::HuImageRemove01,
        #[cfg(feature = "huge")]
        Self::HuInformationCircle,
        #[cfg(feature = "huge")]
        Self::HuInformationDiamond,
        #[cfg(feature = "huge")]
        Self::HuInformationSquare,
        #[cfg(feature = "huge")]
        Self::HuInstagram,
        #[cfg(feature = "huge")]
        Self::HuInvoice01,
        #[cfg(feature = "huge")]
        Self::HuKanban,
        #[cfg(feature = "huge")]
        Self::HuKey01,
        #[cfg(feature = "huge")]
        Self::HuKey02,
        #[cfg(feature = "huge")]
        Self::HuKeyboard,
        #[cfg(feature = "huge")]
        Self::HuKeyboardOff,
        #[cfg(feature = "huge")]
        Self::HuKimiAi,
        #[cfg(feature = "huge")]
        Self::HuLaugh,
        #[cfg(feature = "huge")]
        Self::HuLayers01,
        #[cfg(feature = "huge")]
        Self::HuLayout01,
        #[cfg(feature = "huge")]
        Self::HuLayout02,
        #[cfg(feature = "huge")]
        Self::HuLayout03,
        #[cfg(feature = "huge")]
        Self::HuLayout04,
        #[cfg(feature = "huge")]
        Self::HuLayout05,
        #[cfg(feature = "huge")]
        Self::HuLayout06,
        #[cfg(feature = "huge")]
        Self::HuLayout07,
        #[cfg(feature = "huge")]
        Self::HuLayoutAlignBottom,
        #[cfg(feature = "huge")]
        Self::HuLayoutAlignLeft,
        #[cfg(feature = "huge")]
        Self::HuLayoutAlignRight,
        #[cfg(feature = "huge")]
        Self::HuLayoutAlignTop,
        #[cfg(feature = "huge")]
        Self::HuLayoutDashboard,
        #[cfg(feature = "huge")]
        Self::HuLayoutGrid,
        #[cfg(feature = "huge")]
        Self::HuLayoutList,
        #[cfg(feature = "huge")]
        Self::HuLayoutPanelLeft,
        #[cfg(feature = "huge")]
        Self::HuLayoutPanelTop,
        #[cfg(feature = "huge")]
        Self::HuLayoutTemplate,
        #[cfg(feature = "huge")]
        Self::HuLayoutThreeColumn,
        #[cfg(feature = "huge")]
        Self::HuLayoutThreeRow,
        #[cfg(feature = "huge")]
        Self::HuLayoutTwoColumn,
        #[cfg(feature = "huge")]
        Self::HuLayoutTwoRow,
        #[cfg(feature = "huge")]
        Self::HuLeftToRightListBullet,
        #[cfg(feature = "huge")]
        Self::HuLeftToRightListNumber,
        #[cfg(feature = "huge")]
        Self::HuLightbulb,
        #[cfg(feature = "huge")]
        Self::HuLightbulbOff,
        #[cfg(feature = "huge")]
        Self::HuLink01,
        #[cfg(feature = "huge")]
        Self::HuLinkOff,
        #[cfg(feature = "huge")]
        Self::HuLinkedin01,
        #[cfg(feature = "huge")]
        Self::HuListView,
        #[cfg(feature = "huge")]
        Self::HuLoading01,
        #[cfg(feature = "huge")]
        Self::HuLoading02,
        #[cfg(feature = "huge")]
        Self::HuLocation01,
        #[cfg(feature = "huge")]
        Self::HuLocationAdd01,
        #[cfg(feature = "huge")]
        Self::HuLocationCheck01,
        #[cfg(feature = "huge")]
        Self::HuLocationRemove01,
        #[cfg(feature = "huge")]
        Self::HuLockKeyhole,
        #[cfg(feature = "huge")]
        Self::HuLockKeyholeOpen,
        #[cfg(feature = "huge")]
        Self::HuLockOpen,
        #[cfg(feature = "huge")]
        Self::HuLockPassword,
        #[cfg(feature = "huge")]
        Self::HuLogin01,
        #[cfg(feature = "huge")]
        Self::HuLogout01,
        #[cfg(feature = "huge")]
        Self::HuMail01,
        #[cfg(feature = "huge")]
        Self::HuMailAdd01,
        #[cfg(feature = "huge")]
        Self::HuMailCheck,
        #[cfg(feature = "huge")]
        Self::HuMailMinus01,
        #[cfg(feature = "huge")]
        Self::HuMailOpen01,
        #[cfg(feature = "huge")]
        Self::HuMailRemove01,
        #[cfg(feature = "huge")]
        Self::HuMastodon,
        #[cfg(feature = "huge")]
        Self::HuMaximizeScreen,
        #[cfg(feature = "huge")]
        Self::HuMediumSquare,
        #[cfg(feature = "huge")]
        Self::HuMegaphone01,
        #[cfg(feature = "huge")]
        Self::HuMegaphoneOff,
        #[cfg(feature = "huge")]
        Self::HuMenu01,
        #[cfg(feature = "huge")]
        Self::HuMenu02,
        #[cfg(feature = "huge")]
        Self::HuMessage01,
        #[cfg(feature = "huge")]
        Self::HuMic01,
        #[cfg(feature = "huge")]
        Self::HuMicOff01,
        #[cfg(feature = "huge")]
        Self::HuMicrosoft,
        #[cfg(feature = "huge")]
        Self::HuMicrosoftAdmin,
        #[cfg(feature = "huge")]
        Self::HuMinimizeScreen,
        #[cfg(feature = "huge")]
        Self::HuMinusSign,
        #[cfg(feature = "huge")]
        Self::HuMinusSignCircle,
        #[cfg(feature = "huge")]
        Self::HuMinusSignSquare,
        #[cfg(feature = "huge")]
        Self::HuMistral,
        #[cfg(feature = "huge")]
        Self::HuMoneyBag01,
        #[cfg(feature = "huge")]
        Self::HuMoon01,
        #[cfg(feature = "huge")]
        Self::HuMoreHorizontal,
        #[cfg(feature = "huge")]
        Self::HuMoreVertical,
        #[cfg(feature = "huge")]
        Self::HuMousePointerClick01,
        #[cfg(feature = "huge")]
        Self::HuMusic01,
        #[cfg(feature = "huge")]
        Self::HuMusicNote01,
        #[cfg(feature = "huge")]
        Self::HuNeutral,
        #[cfg(feature = "huge")]
        Self::HuNewTwitter,
        #[cfg(feature = "huge")]
        Self::HuNewTwitterRectangle,
        #[cfg(feature = "huge")]
        Self::HuNewspaper,
        #[cfg(feature = "huge")]
        Self::HuNotebook01,
        #[cfg(feature = "huge")]
        Self::HuNotification,
        #[cfg(feature = "huge")]
        Self::HuNotification02,
        #[cfg(feature = "huge")]
        Self::HuNotificationOff,
        #[cfg(feature = "huge")]
        Self::HuNotificationOff02,
        #[cfg(feature = "huge")]
        Self::HuOffice365,
        #[cfg(feature = "huge")]
        Self::HuPackageDelivered,
        #[cfg(feature = "huge")]
        Self::HuPaintBrush01,
        #[cfg(feature = "huge")]
        Self::HuPalette,
        #[cfg(feature = "huge")]
        Self::HuPanelBottom,
        #[cfg(feature = "huge")]
        Self::HuPanelBottomClose,
        #[cfg(feature = "huge")]
        Self::HuPanelBottomOpen,
        #[cfg(feature = "huge")]
        Self::HuPanelLeft,
        #[cfg(feature = "huge")]
        Self::HuPanelLeftClose,
        #[cfg(feature = "huge")]
        Self::HuPanelLeftOpen,
        #[cfg(feature = "huge")]
        Self::HuPanelRight,
        #[cfg(feature = "huge")]
        Self::HuPanelRightClose,
        #[cfg(feature = "huge")]
        Self::HuPanelRightOpen,
        #[cfg(feature = "huge")]
        Self::HuPanelTop,
        #[cfg(feature = "huge")]
        Self::HuPanelTopClose,
        #[cfg(feature = "huge")]
        Self::HuPanelTopOpen,
        #[cfg(feature = "huge")]
        Self::HuPassport,
        #[cfg(feature = "huge")]
        Self::HuPassportExpired,
        #[cfg(feature = "huge")]
        Self::HuPassportValid,
        #[cfg(feature = "huge")]
        Self::HuPasswordValidation,
        #[cfg(feature = "huge")]
        Self::HuPause,
        #[cfg(feature = "huge")]
        Self::HuPaymentSuccess01,
        #[cfg(feature = "huge")]
        Self::HuPen01,
        #[cfg(feature = "huge")]
        Self::HuPencil,
        #[cfg(feature = "huge")]
        Self::HuPencilOff,
        #[cfg(feature = "huge")]
        Self::HuPercent,
        #[cfg(feature = "huge")]
        Self::HuPerplexityAi,
        #[cfg(feature = "huge")]
        Self::HuPhone,
        #[cfg(feature = "huge")]
        Self::HuPhoneIncoming,
        #[cfg(feature = "huge")]
        Self::HuPhoneMissed,
        #[cfg(feature = "huge")]
        Self::HuPhoneOff,
        #[cfg(feature = "huge")]
        Self::HuPhoneOutgoing,
        #[cfg(feature = "huge")]
        Self::HuPinterest,
        #[cfg(feature = "huge")]
        Self::HuPlay,
        #[cfg(feature = "huge")]
        Self::HuPlaylist01,
        #[cfg(feature = "huge")]
        Self::HuPodcast,
        #[cfg(feature = "huge")]
        Self::HuPrinter,
        #[cfg(feature = "huge")]
        Self::HuPrinterOff,
        #[cfg(feature = "huge")]
        Self::HuQrCode01,
        #[cfg(feature = "huge")]
        Self::HuQrCodeScan,
        #[cfg(feature = "huge")]
        Self::HuQuote,
        #[cfg(feature = "huge")]
        Self::HuQwen,
        #[cfg(feature = "huge")]
        Self::HuReceipt,
        #[cfg(feature = "huge")]
        Self::HuReddit,
        #[cfg(feature = "huge")]
        Self::HuRedo,
        #[cfg(feature = "huge")]
        Self::HuRefresh01,
        #[cfg(feature = "huge")]
        Self::HuRepeat,
        #[cfg(feature = "huge")]
        Self::HuRepeatOff,
        #[cfg(feature = "huge")]
        Self::HuRepeatOne01,
        #[cfg(feature = "huge")]
        Self::HuRepository,
        #[cfg(feature = "huge")]
        Self::HuReturnRequest,
        #[cfg(feature = "huge")]
        Self::HuRocket01,
        #[cfg(feature = "huge")]
        Self::HuSad01,
        #[cfg(feature = "huge")]
        Self::HuSave,
        #[cfg(feature = "huge")]
        Self::HuSaveOff,
        #[cfg(feature = "huge")]
        Self::HuScan,
        #[cfg(feature = "huge")]
        Self::HuScissor01,
        #[cfg(feature = "huge")]
        Self::HuScroll01,
        #[cfg(feature = "huge")]
        Self::HuSearch,
        #[cfg(feature = "huge")]
        Self::HuSecurityBlock,
        #[cfg(feature = "huge")]
        Self::HuSecurityCheck,
        #[cfg(feature = "huge")]
        Self::HuSecurityLock,
        #[cfg(feature = "huge")]
        Self::HuSecurityWarning,
        #[cfg(feature = "huge")]
        Self::HuSend,
        #[cfg(feature = "huge")]
        Self::HuServer,
        #[cfg(feature = "huge")]
        Self::HuServerOff,
        #[cfg(feature = "huge")]
        Self::HuSettings01,
        #[cfg(feature = "huge")]
        Self::HuSettings02,
        #[cfg(feature = "huge")]
        Self::HuShare01,
        #[cfg(feature = "huge")]
        Self::HuShield01,
        #[cfg(feature = "huge")]
        Self::HuShield02,
        #[cfg(feature = "huge")]
        Self::HuShieldAlert,
        #[cfg(feature = "huge")]
        Self::HuShieldCheck,
        #[cfg(feature = "huge")]
        Self::HuShieldMinus,
        #[cfg(feature = "huge")]
        Self::HuShieldOff,
        #[cfg(feature = "huge")]
        Self::HuShieldPlus,
        #[cfg(feature = "huge")]
        Self::HuShieldX,
        #[cfg(feature = "huge")]
        Self::HuShoppingBag01,
        #[cfg(feature = "huge")]
        Self::HuShoppingBagAdd,
        #[cfg(feature = "huge")]
        Self::HuShoppingBagCheck,
        #[cfg(feature = "huge")]
        Self::HuShoppingBagRemove,
        #[cfg(feature = "huge")]
        Self::HuShoppingBasket01,
        #[cfg(feature = "huge")]
        Self::HuShoppingBasketAdd01,
        #[cfg(feature = "huge")]
        Self::HuShoppingBasketRemove01,
        #[cfg(feature = "huge")]
        Self::HuShoppingCart01,
        #[cfg(feature = "huge")]
        Self::HuShoppingCartAdd01,
        #[cfg(feature = "huge")]
        Self::HuShoppingCartCheck01,
        #[cfg(feature = "huge")]
        Self::HuShoppingCartRemove01,
        #[cfg(feature = "huge")]
        Self::HuShuffle,
        #[cfg(feature = "huge")]
        Self::HuSidebarBottom,
        #[cfg(feature = "huge")]
        Self::HuSidebarLeft,
        #[cfg(feature = "huge")]
        Self::HuSidebarRight,
        #[cfg(feature = "huge")]
        Self::HuSidebarTop,
        #[cfg(feature = "huge")]
        Self::HuSiri,
        #[cfg(feature = "huge")]
        Self::HuSiriNew,
        #[cfg(feature = "huge")]
        Self::HuSkype,
        #[cfg(feature = "huge")]
        Self::HuSlack,
        #[cfg(feature = "huge")]
        Self::HuSlidersHorizontal,
        #[cfg(feature = "huge")]
        Self::HuSlidersVertical,
        #[cfg(feature = "huge")]
        Self::HuSmile,
        #[cfg(feature = "huge")]
        Self::HuSnapchat,
        #[cfg(feature = "huge")]
        Self::HuSorting01,
        #[cfg(feature = "huge")]
        Self::HuSortingDown,
        #[cfg(feature = "huge")]
        Self::HuSortingUp,
        #[cfg(feature = "huge")]
        Self::HuSparkle,
        #[cfg(feature = "huge")]
        Self::HuSparkles,
        #[cfg(feature = "huge")]
        Self::HuSpeaker01,
        #[cfg(feature = "huge")]
        Self::HuSpotify,
        #[cfg(feature = "huge")]
        Self::HuStar,
        #[cfg(feature = "huge")]
        Self::HuStarOff,
        #[cfg(feature = "huge")]
        Self::HuStop,
        #[cfg(feature = "huge")]
        Self::HuStore01,
        #[cfg(feature = "huge")]
        Self::HuStoreAdd01,
        #[cfg(feature = "huge")]
        Self::HuStoreRemove01,
        #[cfg(feature = "huge")]
        Self::HuSun01,
        #[cfg(feature = "huge")]
        Self::HuTable,
        #[cfg(feature = "huge")]
        Self::HuTag01,
        #[cfg(feature = "huge")]
        Self::HuTarget01,
        #[cfg(feature = "huge")]
        Self::HuTask01,
        #[cfg(feature = "huge")]
        Self::HuTaskAdd01,
        #[cfg(feature = "huge")]
        Self::HuTaskRemove01,
        #[cfg(feature = "huge")]
        Self::HuTelegram,
        #[cfg(feature = "huge")]
        Self::HuTerminal,
        #[cfg(feature = "huge")]
        Self::HuText,
        #[cfg(feature = "huge")]
        Self::HuTextAlignCenter,
        #[cfg(feature = "huge")]
        Self::HuTextAlignJustify,
        #[cfg(feature = "huge")]
        Self::HuTextAlignLeft,
        #[cfg(feature = "huge")]
        Self::HuTextAlignRight,
        #[cfg(feature = "huge")]
        Self::HuTextBold,
        #[cfg(feature = "huge")]
        Self::HuTextFont,
        #[cfg(feature = "huge")]
        Self::HuTextIndentLess,
        #[cfg(feature = "huge")]
        Self::HuTextIndentMore,
        #[cfg(feature = "huge")]
        Self::HuTextItalic,
        #[cfg(feature = "huge")]
        Self::HuTextStrikethrough,
        #[cfg(feature = "huge")]
        Self::HuTextUnderline,
        #[cfg(feature = "huge")]
        Self::HuThreads,
        #[cfg(feature = "huge")]
        Self::HuThreadsRectangle,
        #[cfg(feature = "huge")]
        Self::HuThumbsDown,
        #[cfg(feature = "huge")]
        Self::HuThumbsUp,
        #[cfg(feature = "huge")]
        Self::HuTiktok,
        #[cfg(feature = "huge")]
        Self::HuTimer01,
        #[cfg(feature = "huge")]
        Self::HuTimerOff,
        #[cfg(feature = "huge")]
        Self::HuTimerReset,
        #[cfg(feature = "huge")]
        Self::HuToggleOff,
        #[cfg(feature = "huge")]
        Self::HuToggleOn,
        #[cfg(feature = "huge")]
        Self::HuTrophy,
        #[cfg(feature = "huge")]
        Self::HuTwitch,
        #[cfg(feature = "huge")]
        Self::HuTwitter,
        #[cfg(feature = "huge")]
        Self::HuTwitterSquare,
        #[cfg(feature = "huge")]
        Self::HuUndo,
        #[cfg(feature = "huge")]
        Self::HuUpload01,
        #[cfg(feature = "huge")]
        Self::HuUser,
        #[cfg(feature = "huge")]
        Self::HuUserAdd01,
        #[cfg(feature = "huge")]
        Self::HuUserBlock01,
        #[cfg(feature = "huge")]
        Self::HuUserCheck01,
        #[cfg(feature = "huge")]
        Self::HuUserCircle,
        #[cfg(feature = "huge")]
        Self::HuUserGroup,
        #[cfg(feature = "huge")]
        Self::HuUserMinus01,
        #[cfg(feature = "huge")]
        Self::HuUserRemove01,
        #[cfg(feature = "huge")]
        Self::HuUserSettings01,
        #[cfg(feature = "huge")]
        Self::HuVideo01,
        #[cfg(feature = "huge")]
        Self::HuVideo02,
        #[cfg(feature = "huge")]
        Self::HuVideoOff,
        #[cfg(feature = "huge")]
        Self::HuVkSquare,
        #[cfg(feature = "huge")]
        Self::HuVolume01,
        #[cfg(feature = "huge")]
        Self::HuVolumeHigh,
        #[cfg(feature = "huge")]
        Self::HuVolumeMinus,
        #[cfg(feature = "huge")]
        Self::HuVolumeMute01,
        #[cfg(feature = "huge")]
        Self::HuVolumeMute02,
        #[cfg(feature = "huge")]
        Self::HuVolumeOff,
        #[cfg(feature = "huge")]
        Self::HuVolumeUp,
        #[cfg(feature = "huge")]
        Self::HuWallet01,
        #[cfg(feature = "huge")]
        Self::HuWalletAdd01,
        #[cfg(feature = "huge")]
        Self::HuWalletRemove01,
        #[cfg(feature = "huge")]
        Self::HuWaze,
        #[cfg(feature = "huge")]
        Self::HuWebhook,
        #[cfg(feature = "huge")]
        Self::HuWebhookOff,
        #[cfg(feature = "huge")]
        Self::HuWhatsapp,
        #[cfg(feature = "huge")]
        Self::HuWifi01,
        #[cfg(feature = "huge")]
        Self::HuWifiOff01,
        #[cfg(feature = "huge")]
        Self::HuWindowsNew,
        #[cfg(feature = "huge")]
        Self::HuWindowsOld,
        #[cfg(feature = "huge")]
        Self::HuWorkflow,
        #[cfg(feature = "huge")]
        Self::HuWpsOffice,
        #[cfg(feature = "huge")]
        Self::HuWpsOfficeRectangle,
        #[cfg(feature = "huge")]
        Self::HuYoutube,
        #[cfg(feature = "huge")]
        Self::HuZoomIn,
        #[cfg(feature = "huge")]
        Self::HuZoomOut,
    ];

    /// Returns the static SVG + keyframe definition for this icon.
    #[must_use]
    pub const fn def(self) -> &'static IconDef {
        match self {
            #[cfg(feature = "lucide")]
            Self::LuAArrowDown => &lucide::LU_A_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuAArrowUp => &lucide::LU_A_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuAccessibility => &lucide::LU_ACCESSIBILITY,
            #[cfg(feature = "lucide")]
            Self::LuActivity => &lucide::LU_ACTIVITY,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClock => &lucide::LU_ALARM_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockCheck => &lucide::LU_ALARM_CLOCK_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockMinus => &lucide::LU_ALARM_CLOCK_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockOff => &lucide::LU_ALARM_CLOCK_OFF,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockPlus => &lucide::LU_ALARM_CLOCK_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuAlignCenter => &lucide::LU_ALIGN_CENTER,
            #[cfg(feature = "lucide")]
            Self::LuAlignJustify => &lucide::LU_ALIGN_JUSTIFY,
            #[cfg(feature = "lucide")]
            Self::LuAlignLeft => &lucide::LU_ALIGN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuAlignRight => &lucide::LU_ALIGN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuAnchor => &lucide::LU_ANCHOR,
            #[cfg(feature = "lucide")]
            Self::LuAngry => &lucide::LU_ANGRY,
            #[cfg(feature = "lucide")]
            Self::LuAnnoyed => &lucide::LU_ANNOYED,
            #[cfg(feature = "lucide")]
            Self::LuAppWindow => &lucide::LU_APP_WINDOW,
            #[cfg(feature = "lucide")]
            Self::LuArchive => &lucide::LU_ARCHIVE,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigDown => &lucide::LU_ARROW_BIG_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigDownDash => &lucide::LU_ARROW_BIG_DOWN_DASH,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigLeft => &lucide::LU_ARROW_BIG_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigLeftDash => &lucide::LU_ARROW_BIG_LEFT_DASH,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigRight => &lucide::LU_ARROW_BIG_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigRightDash => &lucide::LU_ARROW_BIG_RIGHT_DASH,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigUp => &lucide::LU_ARROW_BIG_UP,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigUpDash => &lucide::LU_ARROW_BIG_UP_DASH,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown => &lucide::LU_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown01 => &lucide::LU_ARROW_DOWN_0_1,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown10 => &lucide::LU_ARROW_DOWN_1_0,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownAZ => &lucide::LU_ARROW_DOWN_A_Z,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownFromLine => &lucide::LU_ARROW_DOWN_FROM_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownLeft => &lucide::LU_ARROW_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownNarrowWide => &lucide::LU_ARROW_DOWN_NARROW_WIDE,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownRight => &lucide::LU_ARROW_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownToDot => &lucide::LU_ARROW_DOWN_TO_DOT,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownToLine => &lucide::LU_ARROW_DOWN_TO_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownUp => &lucide::LU_ARROW_DOWN_UP,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownWideNarrow => &lucide::LU_ARROW_DOWN_WIDE_NARROW,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownZA => &lucide::LU_ARROW_DOWN_Z_A,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeft => &lucide::LU_ARROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftFromLine => &lucide::LU_ARROW_LEFT_FROM_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftRight => &lucide::LU_ARROW_LEFT_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftToLine => &lucide::LU_ARROW_LEFT_TO_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowRight => &lucide::LU_ARROW_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightFromLine => &lucide::LU_ARROW_RIGHT_FROM_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightLeft => &lucide::LU_ARROW_RIGHT_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightToLine => &lucide::LU_ARROW_RIGHT_TO_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp => &lucide::LU_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp01 => &lucide::LU_ARROW_UP_0_1,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp10 => &lucide::LU_ARROW_UP_1_0,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpAZ => &lucide::LU_ARROW_UP_A_Z,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpDown => &lucide::LU_ARROW_UP_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpFromDot => &lucide::LU_ARROW_UP_FROM_DOT,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpFromLine => &lucide::LU_ARROW_UP_FROM_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpLeft => &lucide::LU_ARROW_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpNarrowWide => &lucide::LU_ARROW_UP_NARROW_WIDE,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpRight => &lucide::LU_ARROW_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpToLine => &lucide::LU_ARROW_UP_TO_LINE,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpWideNarrow => &lucide::LU_ARROW_UP_WIDE_NARROW,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpZA => &lucide::LU_ARROW_UP_Z_A,
            #[cfg(feature = "lucide")]
            Self::LuAtSign => &lucide::LU_AT_SIGN,
            #[cfg(feature = "lucide")]
            Self::LuAtom => &lucide::LU_ATOM,
            #[cfg(feature = "lucide")]
            Self::LuAudioLines => &lucide::LU_AUDIO_LINES,
            #[cfg(feature = "lucide")]
            Self::LuAudioLinesOff => &lucide::LU_AUDIO_LINES_OFF,
            #[cfg(feature = "lucide")]
            Self::LuAudioLinesX => &lucide::LU_AUDIO_LINES_X,
            #[cfg(feature = "lucide")]
            Self::LuAudioWaveform => &lucide::LU_AUDIO_WAVEFORM,
            #[cfg(feature = "lucide")]
            Self::LuBadgeCent => &lucide::LU_BADGE_CENT,
            #[cfg(feature = "lucide")]
            Self::LuBadgeCheck => &lucide::LU_BADGE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuBadgeDollarSign => &lucide::LU_BADGE_DOLLAR_SIGN,
            #[cfg(feature = "lucide")]
            Self::LuBadgeInfo => &lucide::LU_BADGE_INFO,
            #[cfg(feature = "lucide")]
            Self::LuBadgePercent => &lucide::LU_BADGE_PERCENT,
            #[cfg(feature = "lucide")]
            Self::LuBaggageClaim => &lucide::LU_BAGGAGE_CLAIM,
            #[cfg(feature = "lucide")]
            Self::LuBan => &lucide::LU_BAN,
            #[cfg(feature = "lucide")]
            Self::LuBanknote => &lucide::LU_BANKNOTE,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteArrowDown => &lucide::LU_BANKNOTE_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteArrowUp => &lucide::LU_BANKNOTE_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteCheck => &lucide::LU_BANKNOTE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteX => &lucide::LU_BANKNOTE_X,
            #[cfg(feature = "lucide")]
            Self::LuBarcode => &lucide::LU_BARCODE,
            #[cfg(feature = "lucide")]
            Self::LuBattery => &lucide::LU_BATTERY,
            #[cfg(feature = "lucide")]
            Self::LuBatteryCharging => &lucide::LU_BATTERY_CHARGING,
            #[cfg(feature = "lucide")]
            Self::LuBatteryFull => &lucide::LU_BATTERY_FULL,
            #[cfg(feature = "lucide")]
            Self::LuBatteryLow => &lucide::LU_BATTERY_LOW,
            #[cfg(feature = "lucide")]
            Self::LuBatteryMedium => &lucide::LU_BATTERY_MEDIUM,
            #[cfg(feature = "lucide")]
            Self::LuBatteryPlus => &lucide::LU_BATTERY_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuBatteryWarning => &lucide::LU_BATTERY_WARNING,
            #[cfg(feature = "lucide")]
            Self::LuBell => &lucide::LU_BELL,
            #[cfg(feature = "lucide")]
            Self::LuBellDot => &lucide::LU_BELL_DOT,
            #[cfg(feature = "lucide")]
            Self::LuBellElectric => &lucide::LU_BELL_ELECTRIC,
            #[cfg(feature = "lucide")]
            Self::LuBellMinus => &lucide::LU_BELL_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuBellOff => &lucide::LU_BELL_OFF,
            #[cfg(feature = "lucide")]
            Self::LuBellPlus => &lucide::LU_BELL_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuBellRing => &lucide::LU_BELL_RING,
            #[cfg(feature = "lucide")]
            Self::LuBicepsFlexed => &lucide::LU_BICEPS_FLEXED,
            #[cfg(feature = "lucide")]
            Self::LuBike => &lucide::LU_BIKE,
            #[cfg(feature = "lucide")]
            Self::LuBitcoin => &lucide::LU_BITCOIN,
            #[cfg(feature = "lucide")]
            Self::LuBlend => &lucide::LU_BLEND,
            #[cfg(feature = "lucide")]
            Self::LuBlocks => &lucide::LU_BLOCKS,
            #[cfg(feature = "lucide")]
            Self::LuBluetooth => &lucide::LU_BLUETOOTH,
            #[cfg(feature = "lucide")]
            Self::LuBold => &lucide::LU_BOLD,
            #[cfg(feature = "lucide")]
            Self::LuBolt => &lucide::LU_BOLT,
            #[cfg(feature = "lucide")]
            Self::LuBookOpen => &lucide::LU_BOOK_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuBookOpenCheck => &lucide::LU_BOOK_OPEN_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuBookOpenText => &lucide::LU_BOOK_OPEN_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuBookmark => &lucide::LU_BOOKMARK,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkCheck => &lucide::LU_BOOKMARK_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkMinus => &lucide::LU_BOOKMARK_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkOff => &lucide::LU_BOOKMARK_OFF,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkPlus => &lucide::LU_BOOKMARK_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkX => &lucide::LU_BOOKMARK_X,
            #[cfg(feature = "lucide")]
            Self::LuBot => &lucide::LU_BOT,
            #[cfg(feature = "lucide")]
            Self::LuBox => &lucide::LU_BOX,
            #[cfg(feature = "lucide")]
            Self::LuBoxes => &lucide::LU_BOXES,
            #[cfg(feature = "lucide")]
            Self::LuBrain => &lucide::LU_BRAIN,
            #[cfg(feature = "lucide")]
            Self::LuBriefcase => &lucide::LU_BRIEFCASE,
            #[cfg(feature = "lucide")]
            Self::LuBringToFront => &lucide::LU_BRING_TO_FRONT,
            #[cfg(feature = "lucide")]
            Self::LuBug => &lucide::LU_BUG,
            #[cfg(feature = "lucide")]
            Self::LuBugOff => &lucide::LU_BUG_OFF,
            #[cfg(feature = "lucide")]
            Self::LuBugPlay => &lucide::LU_BUG_PLAY,
            #[cfg(feature = "lucide")]
            Self::LuBuilding => &lucide::LU_BUILDING,
            #[cfg(feature = "lucide")]
            Self::LuBuilding2 => &lucide::LU_BUILDING_2,
            #[cfg(feature = "lucide")]
            Self::LuBuildingComplex => &lucide::LU_BUILDING_COMPLEX,
            #[cfg(feature = "lucide")]
            Self::LuBuildingComplexPlus => &lucide::LU_BUILDING_COMPLEX_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCalculator => &lucide::LU_CALCULATOR,
            #[cfg(feature = "lucide")]
            Self::LuCalendar => &lucide::LU_CALENDAR,
            #[cfg(feature = "lucide")]
            Self::LuCalendarArrowDown => &lucide::LU_CALENDAR_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuCalendarArrowUp => &lucide::LU_CALENDAR_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuCalendarCheck => &lucide::LU_CALENDAR_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCalendarChevronsRight => &lucide::LU_CALENDAR_CHEVRONS_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCalendarClock => &lucide::LU_CALENDAR_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuCalendarCog => &lucide::LU_CALENDAR_COG,
            #[cfg(feature = "lucide")]
            Self::LuCalendarDays => &lucide::LU_CALENDAR_DAYS,
            #[cfg(feature = "lucide")]
            Self::LuCalendarFold => &lucide::LU_CALENDAR_FOLD,
            #[cfg(feature = "lucide")]
            Self::LuCalendarHeart => &lucide::LU_CALENDAR_HEART,
            #[cfg(feature = "lucide")]
            Self::LuCalendarMinus => &lucide::LU_CALENDAR_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuCalendarOff => &lucide::LU_CALENDAR_OFF,
            #[cfg(feature = "lucide")]
            Self::LuCalendarPlus => &lucide::LU_CALENDAR_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCalendarRange => &lucide::LU_CALENDAR_RANGE,
            #[cfg(feature = "lucide")]
            Self::LuCalendarSearch => &lucide::LU_CALENDAR_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuCalendarSync => &lucide::LU_CALENDAR_SYNC,
            #[cfg(feature = "lucide")]
            Self::LuCalendarX => &lucide::LU_CALENDAR_X,
            #[cfg(feature = "lucide")]
            Self::LuCalendars => &lucide::LU_CALENDARS,
            #[cfg(feature = "lucide")]
            Self::LuCamera => &lucide::LU_CAMERA,
            #[cfg(feature = "lucide")]
            Self::LuCameraOff => &lucide::LU_CAMERA_OFF,
            #[cfg(feature = "lucide")]
            Self::LuCaptions => &lucide::LU_CAPTIONS,
            #[cfg(feature = "lucide")]
            Self::LuCar => &lucide::LU_CAR,
            #[cfg(feature = "lucide")]
            Self::LuCaseLower => &lucide::LU_CASE_LOWER,
            #[cfg(feature = "lucide")]
            Self::LuCaseSensitive => &lucide::LU_CASE_SENSITIVE,
            #[cfg(feature = "lucide")]
            Self::LuCaseUpper => &lucide::LU_CASE_UPPER,
            #[cfg(feature = "lucide")]
            Self::LuCast => &lucide::LU_CAST,
            #[cfg(feature = "lucide")]
            Self::LuCat => &lucide::LU_CAT,
            #[cfg(feature = "lucide")]
            Self::LuCctv => &lucide::LU_CCTV,
            #[cfg(feature = "lucide")]
            Self::LuCctvOff => &lucide::LU_CCTV_OFF,
            #[cfg(feature = "lucide")]
            Self::LuChartArea => &lucide::LU_CHART_AREA,
            #[cfg(feature = "lucide")]
            Self::LuChartBar => &lucide::LU_CHART_BAR,
            #[cfg(feature = "lucide")]
            Self::LuChartBarBig => &lucide::LU_CHART_BAR_BIG,
            #[cfg(feature = "lucide")]
            Self::LuChartBarDecreasing => &lucide::LU_CHART_BAR_DECREASING,
            #[cfg(feature = "lucide")]
            Self::LuChartBarIncreasing => &lucide::LU_CHART_BAR_INCREASING,
            #[cfg(feature = "lucide")]
            Self::LuChartCandlestick => &lucide::LU_CHART_CANDLESTICK,
            #[cfg(feature = "lucide")]
            Self::LuChartColumn => &lucide::LU_CHART_COLUMN,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnBig => &lucide::LU_CHART_COLUMN_BIG,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnDecreasing => &lucide::LU_CHART_COLUMN_DECREASING,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnIncreasing => &lucide::LU_CHART_COLUMN_INCREASING,
            #[cfg(feature = "lucide")]
            Self::LuChartGantt => &lucide::LU_CHART_GANTT,
            #[cfg(feature = "lucide")]
            Self::LuChartLine => &lucide::LU_CHART_LINE,
            #[cfg(feature = "lucide")]
            Self::LuChartNetwork => &lucide::LU_CHART_NETWORK,
            #[cfg(feature = "lucide")]
            Self::LuChartNoAxesColumn => &lucide::LU_CHART_NO_AXES_COLUMN,
            #[cfg(feature = "lucide")]
            Self::LuChartNoAxesCombined => &lucide::LU_CHART_NO_AXES_COMBINED,
            #[cfg(feature = "lucide")]
            Self::LuChartPie => &lucide::LU_CHART_PIE,
            #[cfg(feature = "lucide")]
            Self::LuChartScatter => &lucide::LU_CHART_SCATTER,
            #[cfg(feature = "lucide")]
            Self::LuChartSpline => &lucide::LU_CHART_SPLINE,
            #[cfg(feature = "lucide")]
            Self::LuCheck => &lucide::LU_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCheckCheck => &lucide::LU_CHECK_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuChevronDown => &lucide::LU_CHEVRON_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuChevronFirst => &lucide::LU_CHEVRON_FIRST,
            #[cfg(feature = "lucide")]
            Self::LuChevronLast => &lucide::LU_CHEVRON_LAST,
            #[cfg(feature = "lucide")]
            Self::LuChevronLeft => &lucide::LU_CHEVRON_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuChevronRight => &lucide::LU_CHEVRON_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuChevronUp => &lucide::LU_CHEVRON_UP,
            #[cfg(feature = "lucide")]
            Self::LuChevronsDown => &lucide::LU_CHEVRONS_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuChevronsDownUp => &lucide::LU_CHEVRONS_DOWN_UP,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeft => &lucide::LU_CHEVRONS_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeftRight => &lucide::LU_CHEVRONS_LEFT_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeftRightEllipsis => &lucide::LU_CHEVRONS_LEFT_RIGHT_ELLIPSIS,
            #[cfg(feature = "lucide")]
            Self::LuChevronsRight => &lucide::LU_CHEVRONS_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuChevronsRightLeft => &lucide::LU_CHEVRONS_RIGHT_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuChevronsUp => &lucide::LU_CHEVRONS_UP,
            #[cfg(feature = "lucide")]
            Self::LuChevronsUpDown => &lucide::LU_CHEVRONS_UP_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuChrome => &lucide::LU_CHROME,
            #[cfg(feature = "lucide")]
            Self::LuCircle => &lucide::LU_CIRCLE,
            #[cfg(feature = "lucide")]
            Self::LuCircleAlert => &lucide::LU_CIRCLE_ALERT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowDown => &lucide::LU_CIRCLE_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowLeft => &lucide::LU_CIRCLE_ARROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutDownLeft => &lucide::LU_CIRCLE_ARROW_OUT_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutDownRight => &lucide::LU_CIRCLE_ARROW_OUT_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutUpLeft => &lucide::LU_CIRCLE_ARROW_OUT_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutUpRight => &lucide::LU_CIRCLE_ARROW_OUT_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowRight => &lucide::LU_CIRCLE_ARROW_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowUp => &lucide::LU_CIRCLE_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuCircleCheck => &lucide::LU_CIRCLE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCircleCheckBig => &lucide::LU_CIRCLE_CHECK_BIG,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronDown => &lucide::LU_CIRCLE_CHEVRON_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronLeft => &lucide::LU_CIRCLE_CHEVRON_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronRight => &lucide::LU_CIRCLE_CHEVRON_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronUp => &lucide::LU_CIRCLE_CHEVRON_UP,
            #[cfg(feature = "lucide")]
            Self::LuCircleDashed => &lucide::LU_CIRCLE_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuCircleDollarSign => &lucide::LU_CIRCLE_DOLLAR_SIGN,
            #[cfg(feature = "lucide")]
            Self::LuCircleDot => &lucide::LU_CIRCLE_DOT,
            #[cfg(feature = "lucide")]
            Self::LuCircleEllipsis => &lucide::LU_CIRCLE_ELLIPSIS,
            #[cfg(feature = "lucide")]
            Self::LuCircleEuro => &lucide::LU_CIRCLE_EURO,
            #[cfg(feature = "lucide")]
            Self::LuCircleMinus => &lucide::LU_CIRCLE_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuCircleOff => &lucide::LU_CIRCLE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuCirclePause => &lucide::LU_CIRCLE_PAUSE,
            #[cfg(feature = "lucide")]
            Self::LuCirclePercent => &lucide::LU_CIRCLE_PERCENT,
            #[cfg(feature = "lucide")]
            Self::LuCirclePlay => &lucide::LU_CIRCLE_PLAY,
            #[cfg(feature = "lucide")]
            Self::LuCirclePlus => &lucide::LU_CIRCLE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCirclePoundSterling => &lucide::LU_CIRCLE_POUND_STERLING,
            #[cfg(feature = "lucide")]
            Self::LuCirclePower => &lucide::LU_CIRCLE_POWER,
            #[cfg(feature = "lucide")]
            Self::LuCircleQuestionMark => &lucide::LU_CIRCLE_QUESTION_MARK,
            #[cfg(feature = "lucide")]
            Self::LuCircleSlash => &lucide::LU_CIRCLE_SLASH,
            #[cfg(feature = "lucide")]
            Self::LuCircleSlash2 => &lucide::LU_CIRCLE_SLASH_2,
            #[cfg(feature = "lucide")]
            Self::LuCircleStar => &lucide::LU_CIRCLE_STAR,
            #[cfg(feature = "lucide")]
            Self::LuCircleStop => &lucide::LU_CIRCLE_STOP,
            #[cfg(feature = "lucide")]
            Self::LuCircleUser => &lucide::LU_CIRCLE_USER,
            #[cfg(feature = "lucide")]
            Self::LuCircleUserRound => &lucide::LU_CIRCLE_USER_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuCircleX => &lucide::LU_CIRCLE_X,
            #[cfg(feature = "lucide")]
            Self::LuClapperboard => &lucide::LU_CLAPPERBOARD,
            #[cfg(feature = "lucide")]
            Self::LuClipboard => &lucide::LU_CLIPBOARD,
            #[cfg(feature = "lucide")]
            Self::LuClipboardCheck => &lucide::LU_CLIPBOARD_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuClipboardClock => &lucide::LU_CLIPBOARD_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuClipboardList => &lucide::LU_CLIPBOARD_LIST,
            #[cfg(feature = "lucide")]
            Self::LuClipboardPaste => &lucide::LU_CLIPBOARD_PASTE,
            #[cfg(feature = "lucide")]
            Self::LuClock => &lucide::LU_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuClockAlert => &lucide::LU_CLOCK_ALERT,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowDown => &lucide::LU_CLOCK_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowLeft => &lucide::LU_CLOCK_ARROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowRight => &lucide::LU_CLOCK_ARROW_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowUp => &lucide::LU_CLOCK_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuClockCheck => &lucide::LU_CLOCK_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuClockFading => &lucide::LU_CLOCK_FADING,
            #[cfg(feature = "lucide")]
            Self::LuClockPlus => &lucide::LU_CLOCK_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCloud => &lucide::LU_CLOUD,
            #[cfg(feature = "lucide")]
            Self::LuCloudCheck => &lucide::LU_CLOUD_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCloudDownload => &lucide::LU_CLOUD_DOWNLOAD,
            #[cfg(feature = "lucide")]
            Self::LuCloudDrizzle => &lucide::LU_CLOUD_DRIZZLE,
            #[cfg(feature = "lucide")]
            Self::LuCloudFog => &lucide::LU_CLOUD_FOG,
            #[cfg(feature = "lucide")]
            Self::LuCloudHail => &lucide::LU_CLOUD_HAIL,
            #[cfg(feature = "lucide")]
            Self::LuCloudLightning => &lucide::LU_CLOUD_LIGHTNING,
            #[cfg(feature = "lucide")]
            Self::LuCloudMoon => &lucide::LU_CLOUD_MOON,
            #[cfg(feature = "lucide")]
            Self::LuCloudMoonRain => &lucide::LU_CLOUD_MOON_RAIN,
            #[cfg(feature = "lucide")]
            Self::LuCloudOff => &lucide::LU_CLOUD_OFF,
            #[cfg(feature = "lucide")]
            Self::LuCloudRain => &lucide::LU_CLOUD_RAIN,
            #[cfg(feature = "lucide")]
            Self::LuCloudRainWind => &lucide::LU_CLOUD_RAIN_WIND,
            #[cfg(feature = "lucide")]
            Self::LuCloudSnow => &lucide::LU_CLOUD_SNOW,
            #[cfg(feature = "lucide")]
            Self::LuCloudSun => &lucide::LU_CLOUD_SUN,
            #[cfg(feature = "lucide")]
            Self::LuCloudSunRain => &lucide::LU_CLOUD_SUN_RAIN,
            #[cfg(feature = "lucide")]
            Self::LuCloudSync => &lucide::LU_CLOUD_SYNC,
            #[cfg(feature = "lucide")]
            Self::LuCloudUpload => &lucide::LU_CLOUD_UPLOAD,
            #[cfg(feature = "lucide")]
            Self::LuCloudy => &lucide::LU_CLOUDY,
            #[cfg(feature = "lucide")]
            Self::LuCode => &lucide::LU_CODE,
            #[cfg(feature = "lucide")]
            Self::LuCodeXml => &lucide::LU_CODE_XML,
            #[cfg(feature = "lucide")]
            Self::LuCoffee => &lucide::LU_COFFEE,
            #[cfg(feature = "lucide")]
            Self::LuCoins => &lucide::LU_COINS,
            #[cfg(feature = "lucide")]
            Self::LuColumns2 => &lucide::LU_COLUMNS_2,
            #[cfg(feature = "lucide")]
            Self::LuColumns3 => &lucide::LU_COLUMNS_3,
            #[cfg(feature = "lucide")]
            Self::LuColumns4 => &lucide::LU_COLUMNS_4,
            #[cfg(feature = "lucide")]
            Self::LuCommand => &lucide::LU_COMMAND,
            #[cfg(feature = "lucide")]
            Self::LuCompass => &lucide::LU_COMPASS,
            #[cfg(feature = "lucide")]
            Self::LuComponent => &lucide::LU_COMPONENT,
            #[cfg(feature = "lucide")]
            Self::LuContact => &lucide::LU_CONTACT,
            #[cfg(feature = "lucide")]
            Self::LuContactRound => &lucide::LU_CONTACT_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuContrast => &lucide::LU_CONTRAST,
            #[cfg(feature = "lucide")]
            Self::LuCookie => &lucide::LU_COOKIE,
            #[cfg(feature = "lucide")]
            Self::LuCopy => &lucide::LU_COPY,
            #[cfg(feature = "lucide")]
            Self::LuCopyCheck => &lucide::LU_COPY_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCopyPlus => &lucide::LU_COPY_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCornerDownLeft => &lucide::LU_CORNER_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCornerDownRight => &lucide::LU_CORNER_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCornerLeftDown => &lucide::LU_CORNER_LEFT_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuCornerLeftUp => &lucide::LU_CORNER_LEFT_UP,
            #[cfg(feature = "lucide")]
            Self::LuCornerRightDown => &lucide::LU_CORNER_RIGHT_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuCornerRightUp => &lucide::LU_CORNER_RIGHT_UP,
            #[cfg(feature = "lucide")]
            Self::LuCornerUpLeft => &lucide::LU_CORNER_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuCornerUpRight => &lucide::LU_CORNER_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuCpu => &lucide::LU_CPU,
            #[cfg(feature = "lucide")]
            Self::LuCreditCard => &lucide::LU_CREDIT_CARD,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardCheck => &lucide::LU_CREDIT_CARD_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardMinus => &lucide::LU_CREDIT_CARD_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardPlus => &lucide::LU_CREDIT_CARD_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardReader => &lucide::LU_CREDIT_CARD_READER,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardX => &lucide::LU_CREDIT_CARD_X,
            #[cfg(feature = "lucide")]
            Self::LuCrop => &lucide::LU_CROP,
            #[cfg(feature = "lucide")]
            Self::LuCrown => &lucide::LU_CROWN,
            #[cfg(feature = "lucide")]
            Self::LuDatabase => &lucide::LU_DATABASE,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseArrowDown => &lucide::LU_DATABASE_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseArrowUp => &lucide::LU_DATABASE_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseBackup => &lucide::LU_DATABASE_BACKUP,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseCheck => &lucide::LU_DATABASE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseMinus => &lucide::LU_DATABASE_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuDatabasePlus => &lucide::LU_DATABASE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseSearch => &lucide::LU_DATABASE_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseX => &lucide::LU_DATABASE_X,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseZap => &lucide::LU_DATABASE_ZAP,
            #[cfg(feature = "lucide")]
            Self::LuDelete => &lucide::LU_DELETE,
            #[cfg(feature = "lucide")]
            Self::LuDiamond => &lucide::LU_DIAMOND,
            #[cfg(feature = "lucide")]
            Self::LuDiamondMinus => &lucide::LU_DIAMOND_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuDiamondPercent => &lucide::LU_DIAMOND_PERCENT,
            #[cfg(feature = "lucide")]
            Self::LuDiamondPlus => &lucide::LU_DIAMOND_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuDice5 => &lucide::LU_DICE_5,
            #[cfg(feature = "lucide")]
            Self::LuDiff => &lucide::LU_DIFF,
            #[cfg(feature = "lucide")]
            Self::LuDisc => &lucide::LU_DISC,
            #[cfg(feature = "lucide")]
            Self::LuDisc2 => &lucide::LU_DISC_2,
            #[cfg(feature = "lucide")]
            Self::LuDisc3 => &lucide::LU_DISC_3,
            #[cfg(feature = "lucide")]
            Self::LuDiscAlbum => &lucide::LU_DISC_ALBUM,
            #[cfg(feature = "lucide")]
            Self::LuDog => &lucide::LU_DOG,
            #[cfg(feature = "lucide")]
            Self::LuDollarSign => &lucide::LU_DOLLAR_SIGN,
            #[cfg(feature = "lucide")]
            Self::LuDoorOpen => &lucide::LU_DOOR_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuDownload => &lucide::LU_DOWNLOAD,
            #[cfg(feature = "lucide")]
            Self::LuDroplet => &lucide::LU_DROPLET,
            #[cfg(feature = "lucide")]
            Self::LuDroplets => &lucide::LU_DROPLETS,
            #[cfg(feature = "lucide")]
            Self::LuDrum => &lucide::LU_DRUM,
            #[cfg(feature = "lucide")]
            Self::LuDumbbell => &lucide::LU_DUMBBELL,
            #[cfg(feature = "lucide")]
            Self::LuEllipsis => &lucide::LU_ELLIPSIS,
            #[cfg(feature = "lucide")]
            Self::LuEllipsisVertical => &lucide::LU_ELLIPSIS_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuEraser => &lucide::LU_ERASER,
            #[cfg(feature = "lucide")]
            Self::LuEuro => &lucide::LU_EURO,
            #[cfg(feature = "lucide")]
            Self::LuExpand => &lucide::LU_EXPAND,
            #[cfg(feature = "lucide")]
            Self::LuExternalLink => &lucide::LU_EXTERNAL_LINK,
            #[cfg(feature = "lucide")]
            Self::LuEye => &lucide::LU_EYE,
            #[cfg(feature = "lucide")]
            Self::LuEyeClosed => &lucide::LU_EYE_CLOSED,
            #[cfg(feature = "lucide")]
            Self::LuEyeOff => &lucide::LU_EYE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuFacebook => &lucide::LU_FACEBOOK,
            #[cfg(feature = "lucide")]
            Self::LuFactory => &lucide::LU_FACTORY,
            #[cfg(feature = "lucide")]
            Self::LuFastForward => &lucide::LU_FAST_FORWARD,
            #[cfg(feature = "lucide")]
            Self::LuFeather => &lucide::LU_FEATHER,
            #[cfg(feature = "lucide")]
            Self::LuFigma => &lucide::LU_FIGMA,
            #[cfg(feature = "lucide")]
            Self::LuFile => &lucide::LU_FILE,
            #[cfg(feature = "lucide")]
            Self::LuFileArchive => &lucide::LU_FILE_ARCHIVE,
            #[cfg(feature = "lucide")]
            Self::LuFileCheck => &lucide::LU_FILE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuFileClock => &lucide::LU_FILE_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuFileCode => &lucide::LU_FILE_CODE,
            #[cfg(feature = "lucide")]
            Self::LuFileDown => &lucide::LU_FILE_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuFileHeart => &lucide::LU_FILE_HEART,
            #[cfg(feature = "lucide")]
            Self::LuFileImage => &lucide::LU_FILE_IMAGE,
            #[cfg(feature = "lucide")]
            Self::LuFileKey => &lucide::LU_FILE_KEY,
            #[cfg(feature = "lucide")]
            Self::LuFileLock => &lucide::LU_FILE_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuFileMinus => &lucide::LU_FILE_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuFileMusic => &lucide::LU_FILE_MUSIC,
            #[cfg(feature = "lucide")]
            Self::LuFilePen => &lucide::LU_FILE_PEN,
            #[cfg(feature = "lucide")]
            Self::LuFilePlus => &lucide::LU_FILE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuFileScan => &lucide::LU_FILE_SCAN,
            #[cfg(feature = "lucide")]
            Self::LuFileSearch => &lucide::LU_FILE_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuFileSpreadsheet => &lucide::LU_FILE_SPREADSHEET,
            #[cfg(feature = "lucide")]
            Self::LuFileTerminal => &lucide::LU_FILE_TERMINAL,
            #[cfg(feature = "lucide")]
            Self::LuFileText => &lucide::LU_FILE_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuFileType => &lucide::LU_FILE_TYPE,
            #[cfg(feature = "lucide")]
            Self::LuFileUp => &lucide::LU_FILE_UP,
            #[cfg(feature = "lucide")]
            Self::LuFileX => &lucide::LU_FILE_X,
            #[cfg(feature = "lucide")]
            Self::LuFiles => &lucide::LU_FILES,
            #[cfg(feature = "lucide")]
            Self::LuFilm => &lucide::LU_FILM,
            #[cfg(feature = "lucide")]
            Self::LuFilter => &lucide::LU_FILTER,
            #[cfg(feature = "lucide")]
            Self::LuFingerprintPattern => &lucide::LU_FINGERPRINT_PATTERN,
            #[cfg(feature = "lucide")]
            Self::LuFish => &lucide::LU_FISH,
            #[cfg(feature = "lucide")]
            Self::LuFlag => &lucide::LU_FLAG,
            #[cfg(feature = "lucide")]
            Self::LuFlagOff => &lucide::LU_FLAG_OFF,
            #[cfg(feature = "lucide")]
            Self::LuFlagTriangleRight => &lucide::LU_FLAG_TRIANGLE_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuFlame => &lucide::LU_FLAME,
            #[cfg(feature = "lucide")]
            Self::LuFlaskConical => &lucide::LU_FLASK_CONICAL,
            #[cfg(feature = "lucide")]
            Self::LuFoldVertical => &lucide::LU_FOLD_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuFolder => &lucide::LU_FOLDER,
            #[cfg(feature = "lucide")]
            Self::LuFolderCheck => &lucide::LU_FOLDER_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuFolderClosed => &lucide::LU_FOLDER_CLOSED,
            #[cfg(feature = "lucide")]
            Self::LuFolderDot => &lucide::LU_FOLDER_DOT,
            #[cfg(feature = "lucide")]
            Self::LuFolderHeart => &lucide::LU_FOLDER_HEART,
            #[cfg(feature = "lucide")]
            Self::LuFolderKey => &lucide::LU_FOLDER_KEY,
            #[cfg(feature = "lucide")]
            Self::LuFolderLock => &lucide::LU_FOLDER_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuFolderMinus => &lucide::LU_FOLDER_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuFolderOpen => &lucide::LU_FOLDER_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuFolderPlus => &lucide::LU_FOLDER_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuFolderSearch => &lucide::LU_FOLDER_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuFolderTree => &lucide::LU_FOLDER_TREE,
            #[cfg(feature = "lucide")]
            Self::LuFolderX => &lucide::LU_FOLDER_X,
            #[cfg(feature = "lucide")]
            Self::LuFootprints => &lucide::LU_FOOTPRINTS,
            #[cfg(feature = "lucide")]
            Self::LuFramer => &lucide::LU_FRAMER,
            #[cfg(feature = "lucide")]
            Self::LuFullscreen => &lucide::LU_FULLSCREEN,
            #[cfg(feature = "lucide")]
            Self::LuFunnelX => &lucide::LU_FUNNEL_X,
            #[cfg(feature = "lucide")]
            Self::LuGalleryHorizontal => &lucide::LU_GALLERY_HORIZONTAL,
            #[cfg(feature = "lucide")]
            Self::LuGamepad => &lucide::LU_GAMEPAD,
            #[cfg(feature = "lucide")]
            Self::LuGauge => &lucide::LU_GAUGE,
            #[cfg(feature = "lucide")]
            Self::LuGem => &lucide::LU_GEM,
            #[cfg(feature = "lucide")]
            Self::LuGeorgianLari => &lucide::LU_GEORGIAN_LARI,
            #[cfg(feature = "lucide")]
            Self::LuGhost => &lucide::LU_GHOST,
            #[cfg(feature = "lucide")]
            Self::LuGift => &lucide::LU_GIFT,
            #[cfg(feature = "lucide")]
            Self::LuGitBranch => &lucide::LU_GIT_BRANCH,
            #[cfg(feature = "lucide")]
            Self::LuGitBranchMinus => &lucide::LU_GIT_BRANCH_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuGitBranchPlus => &lucide::LU_GIT_BRANCH_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuGitCommitHorizontal => &lucide::LU_GIT_COMMIT_HORIZONTAL,
            #[cfg(feature = "lucide")]
            Self::LuGitCommitVertical => &lucide::LU_GIT_COMMIT_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuGitCompare => &lucide::LU_GIT_COMPARE,
            #[cfg(feature = "lucide")]
            Self::LuGitCompareArrows => &lucide::LU_GIT_COMPARE_ARROWS,
            #[cfg(feature = "lucide")]
            Self::LuGitFork => &lucide::LU_GIT_FORK,
            #[cfg(feature = "lucide")]
            Self::LuGitGraph => &lucide::LU_GIT_GRAPH,
            #[cfg(feature = "lucide")]
            Self::LuGitMerge => &lucide::LU_GIT_MERGE,
            #[cfg(feature = "lucide")]
            Self::LuGitMergeConflict => &lucide::LU_GIT_MERGE_CONFLICT,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequest => &lucide::LU_GIT_PULL_REQUEST,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestArrow => &lucide::LU_GIT_PULL_REQUEST_ARROW,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestClosed => &lucide::LU_GIT_PULL_REQUEST_CLOSED,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestCreate => &lucide::LU_GIT_PULL_REQUEST_CREATE,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestCreateArrow => &lucide::LU_GIT_PULL_REQUEST_CREATE_ARROW,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestDraft => &lucide::LU_GIT_PULL_REQUEST_DRAFT,
            #[cfg(feature = "lucide")]
            Self::LuGithub => &lucide::LU_GITHUB,
            #[cfg(feature = "lucide")]
            Self::LuGitlab => &lucide::LU_GITLAB,
            #[cfg(feature = "lucide")]
            Self::LuGlobe => &lucide::LU_GLOBE,
            #[cfg(feature = "lucide")]
            Self::LuGlobeLock => &lucide::LU_GLOBE_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuGraduationCap => &lucide::LU_GRADUATION_CAP,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2 => &lucide::LU_GRID_2X2,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2Check => &lucide::LU_GRID_2X2_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2Plus => &lucide::LU_GRID_2X2_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2X => &lucide::LU_GRID_2X2_X,
            #[cfg(feature = "lucide")]
            Self::LuGrid3x2 => &lucide::LU_GRID_3X2,
            #[cfg(feature = "lucide")]
            Self::LuGrid3x3 => &lucide::LU_GRID_3X3,
            #[cfg(feature = "lucide")]
            Self::LuGripVertical => &lucide::LU_GRIP_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuGuitar => &lucide::LU_GUITAR,
            #[cfg(feature = "lucide")]
            Self::LuHammer => &lucide::LU_HAMMER,
            #[cfg(feature = "lucide")]
            Self::LuHand => &lucide::LU_HAND,
            #[cfg(feature = "lucide")]
            Self::LuHandCoins => &lucide::LU_HAND_COINS,
            #[cfg(feature = "lucide")]
            Self::LuHandHeart => &lucide::LU_HAND_HEART,
            #[cfg(feature = "lucide")]
            Self::LuHandshake => &lucide::LU_HANDSHAKE,
            #[cfg(feature = "lucide")]
            Self::LuHardDrive => &lucide::LU_HARD_DRIVE,
            #[cfg(feature = "lucide")]
            Self::LuHardDriveDownload => &lucide::LU_HARD_DRIVE_DOWNLOAD,
            #[cfg(feature = "lucide")]
            Self::LuHardDriveUpload => &lucide::LU_HARD_DRIVE_UPLOAD,
            #[cfg(feature = "lucide")]
            Self::LuHash => &lucide::LU_HASH,
            #[cfg(feature = "lucide")]
            Self::LuHaze => &lucide::LU_HAZE,
            #[cfg(feature = "lucide")]
            Self::LuHeading => &lucide::LU_HEADING,
            #[cfg(feature = "lucide")]
            Self::LuHeading1 => &lucide::LU_HEADING_1,
            #[cfg(feature = "lucide")]
            Self::LuHeading2 => &lucide::LU_HEADING_2,
            #[cfg(feature = "lucide")]
            Self::LuHeading3 => &lucide::LU_HEADING_3,
            #[cfg(feature = "lucide")]
            Self::LuHeading4 => &lucide::LU_HEADING_4,
            #[cfg(feature = "lucide")]
            Self::LuHeading5 => &lucide::LU_HEADING_5,
            #[cfg(feature = "lucide")]
            Self::LuHeading6 => &lucide::LU_HEADING_6,
            #[cfg(feature = "lucide")]
            Self::LuHeadphoneOff => &lucide::LU_HEADPHONE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuHeadphones => &lucide::LU_HEADPHONES,
            #[cfg(feature = "lucide")]
            Self::LuHeadset => &lucide::LU_HEADSET,
            #[cfg(feature = "lucide")]
            Self::LuHeart => &lucide::LU_HEART,
            #[cfg(feature = "lucide")]
            Self::LuHeartCrack => &lucide::LU_HEART_CRACK,
            #[cfg(feature = "lucide")]
            Self::LuHeartHandshake => &lucide::LU_HEART_HANDSHAKE,
            #[cfg(feature = "lucide")]
            Self::LuHeartMinus => &lucide::LU_HEART_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuHeartOff => &lucide::LU_HEART_OFF,
            #[cfg(feature = "lucide")]
            Self::LuHeartPlus => &lucide::LU_HEART_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuHeartPulse => &lucide::LU_HEART_PULSE,
            #[cfg(feature = "lucide")]
            Self::LuHeartX => &lucide::LU_HEART_X,
            #[cfg(feature = "lucide")]
            Self::LuHexagon => &lucide::LU_HEXAGON,
            #[cfg(feature = "lucide")]
            Self::LuHighlighter => &lucide::LU_HIGHLIGHTER,
            #[cfg(feature = "lucide")]
            Self::LuHistory => &lucide::LU_HISTORY,
            #[cfg(feature = "lucide")]
            Self::LuHospital => &lucide::LU_HOSPITAL,
            #[cfg(feature = "lucide")]
            Self::LuHotel => &lucide::LU_HOTEL,
            #[cfg(feature = "lucide")]
            Self::LuHourglass => &lucide::LU_HOURGLASS,
            #[cfg(feature = "lucide")]
            Self::LuHouse => &lucide::LU_HOUSE,
            #[cfg(feature = "lucide")]
            Self::LuHouseCog => &lucide::LU_HOUSE_COG,
            #[cfg(feature = "lucide")]
            Self::LuHouseHeart => &lucide::LU_HOUSE_HEART,
            #[cfg(feature = "lucide")]
            Self::LuHousePlug => &lucide::LU_HOUSE_PLUG,
            #[cfg(feature = "lucide")]
            Self::LuHousePlus => &lucide::LU_HOUSE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuHouseWifi => &lucide::LU_HOUSE_WIFI,
            #[cfg(feature = "lucide")]
            Self::LuImage => &lucide::LU_IMAGE,
            #[cfg(feature = "lucide")]
            Self::LuImageOff => &lucide::LU_IMAGE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuImagePlus => &lucide::LU_IMAGE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuInbox => &lucide::LU_INBOX,
            #[cfg(feature = "lucide")]
            Self::LuIndentDecrease => &lucide::LU_INDENT_DECREASE,
            #[cfg(feature = "lucide")]
            Self::LuIndentIncrease => &lucide::LU_INDENT_INCREASE,
            #[cfg(feature = "lucide")]
            Self::LuIndianRupee => &lucide::LU_INDIAN_RUPEE,
            #[cfg(feature = "lucide")]
            Self::LuInfinity => &lucide::LU_INFINITY,
            #[cfg(feature = "lucide")]
            Self::LuInfo => &lucide::LU_INFO,
            #[cfg(feature = "lucide")]
            Self::LuInstagram => &lucide::LU_INSTAGRAM,
            #[cfg(feature = "lucide")]
            Self::LuItalic => &lucide::LU_ITALIC,
            #[cfg(feature = "lucide")]
            Self::LuJapaneseYen => &lucide::LU_JAPANESE_YEN,
            #[cfg(feature = "lucide")]
            Self::LuKanban => &lucide::LU_KANBAN,
            #[cfg(feature = "lucide")]
            Self::LuKey => &lucide::LU_KEY,
            #[cfg(feature = "lucide")]
            Self::LuKeyRound => &lucide::LU_KEY_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuKeySquare => &lucide::LU_KEY_SQUARE,
            #[cfg(feature = "lucide")]
            Self::LuKeyboard => &lucide::LU_KEYBOARD,
            #[cfg(feature = "lucide")]
            Self::LuLandmark => &lucide::LU_LANDMARK,
            #[cfg(feature = "lucide")]
            Self::LuLanguages => &lucide::LU_LANGUAGES,
            #[cfg(feature = "lucide")]
            Self::LuLaptop => &lucide::LU_LAPTOP,
            #[cfg(feature = "lucide")]
            Self::LuLaptopMinimal => &lucide::LU_LAPTOP_MINIMAL,
            #[cfg(feature = "lucide")]
            Self::LuLaptopMinimalCheck => &lucide::LU_LAPTOP_MINIMAL_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuLayers => &lucide::LU_LAYERS,
            #[cfg(feature = "lucide")]
            Self::LuLayoutDashboard => &lucide::LU_LAYOUT_DASHBOARD,
            #[cfg(feature = "lucide")]
            Self::LuLayoutGrid => &lucide::LU_LAYOUT_GRID,
            #[cfg(feature = "lucide")]
            Self::LuLayoutList => &lucide::LU_LAYOUT_LIST,
            #[cfg(feature = "lucide")]
            Self::LuLayoutPanelLeft => &lucide::LU_LAYOUT_PANEL_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuLayoutPanelTop => &lucide::LU_LAYOUT_PANEL_TOP,
            #[cfg(feature = "lucide")]
            Self::LuLayoutTemplate => &lucide::LU_LAYOUT_TEMPLATE,
            #[cfg(feature = "lucide")]
            Self::LuLeaf => &lucide::LU_LEAF,
            #[cfg(feature = "lucide")]
            Self::LuLifeBuoy => &lucide::LU_LIFE_BUOY,
            #[cfg(feature = "lucide")]
            Self::LuLightbulb => &lucide::LU_LIGHTBULB,
            #[cfg(feature = "lucide")]
            Self::LuLink => &lucide::LU_LINK,
            #[cfg(feature = "lucide")]
            Self::LuLinkedin => &lucide::LU_LINKEDIN,
            #[cfg(feature = "lucide")]
            Self::LuList => &lucide::LU_LIST,
            #[cfg(feature = "lucide")]
            Self::LuListCheck => &lucide::LU_LIST_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuListChecks => &lucide::LU_LIST_CHECKS,
            #[cfg(feature = "lucide")]
            Self::LuListChevronsDownUp => &lucide::LU_LIST_CHEVRONS_DOWN_UP,
            #[cfg(feature = "lucide")]
            Self::LuListChevronsUpDown => &lucide::LU_LIST_CHEVRONS_UP_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuListCollapse => &lucide::LU_LIST_COLLAPSE,
            #[cfg(feature = "lucide")]
            Self::LuListEnd => &lucide::LU_LIST_END,
            #[cfg(feature = "lucide")]
            Self::LuListFilter => &lucide::LU_LIST_FILTER,
            #[cfg(feature = "lucide")]
            Self::LuListFilterPlus => &lucide::LU_LIST_FILTER_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuListMinus => &lucide::LU_LIST_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuListOrdered => &lucide::LU_LIST_ORDERED,
            #[cfg(feature = "lucide")]
            Self::LuListPlus => &lucide::LU_LIST_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuListStart => &lucide::LU_LIST_START,
            #[cfg(feature = "lucide")]
            Self::LuListTodo => &lucide::LU_LIST_TODO,
            #[cfg(feature = "lucide")]
            Self::LuListTree => &lucide::LU_LIST_TREE,
            #[cfg(feature = "lucide")]
            Self::LuListX => &lucide::LU_LIST_X,
            #[cfg(feature = "lucide")]
            Self::LuLoader => &lucide::LU_LOADER,
            #[cfg(feature = "lucide")]
            Self::LuLoaderCircle => &lucide::LU_LOADER_CIRCLE,
            #[cfg(feature = "lucide")]
            Self::LuLocate => &lucide::LU_LOCATE,
            #[cfg(feature = "lucide")]
            Self::LuLocateFixed => &lucide::LU_LOCATE_FIXED,
            #[cfg(feature = "lucide")]
            Self::LuLocateOff => &lucide::LU_LOCATE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuLock => &lucide::LU_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuLockKeyhole => &lucide::LU_LOCK_KEYHOLE,
            #[cfg(feature = "lucide")]
            Self::LuLockKeyholeOpen => &lucide::LU_LOCK_KEYHOLE_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuLockOpen => &lucide::LU_LOCK_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuLogIn => &lucide::LU_LOG_IN,
            #[cfg(feature = "lucide")]
            Self::LuLogOut => &lucide::LU_LOG_OUT,
            #[cfg(feature = "lucide")]
            Self::LuMagnet => &lucide::LU_MAGNET,
            #[cfg(feature = "lucide")]
            Self::LuMail => &lucide::LU_MAIL,
            #[cfg(feature = "lucide")]
            Self::LuMailCheck => &lucide::LU_MAIL_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMailClock => &lucide::LU_MAIL_CLOCK,
            #[cfg(feature = "lucide")]
            Self::LuMailMinus => &lucide::LU_MAIL_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuMailOpen => &lucide::LU_MAIL_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuMailPlus => &lucide::LU_MAIL_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuMailSearch => &lucide::LU_MAIL_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuMailWarning => &lucide::LU_MAIL_WARNING,
            #[cfg(feature = "lucide")]
            Self::LuMailX => &lucide::LU_MAIL_X,
            #[cfg(feature = "lucide")]
            Self::LuMailbox => &lucide::LU_MAILBOX,
            #[cfg(feature = "lucide")]
            Self::LuMails => &lucide::LU_MAILS,
            #[cfg(feature = "lucide")]
            Self::LuMap => &lucide::LU_MAP,
            #[cfg(feature = "lucide")]
            Self::LuMapMinus => &lucide::LU_MAP_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuMapPin => &lucide::LU_MAP_PIN,
            #[cfg(feature = "lucide")]
            Self::LuMapPinCheck => &lucide::LU_MAP_PIN_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMapPinCheckInside => &lucide::LU_MAP_PIN_CHECK_INSIDE,
            #[cfg(feature = "lucide")]
            Self::LuMapPinHouse => &lucide::LU_MAP_PIN_HOUSE,
            #[cfg(feature = "lucide")]
            Self::LuMapPinMinus => &lucide::LU_MAP_PIN_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuMapPinMinusInside => &lucide::LU_MAP_PIN_MINUS_INSIDE,
            #[cfg(feature = "lucide")]
            Self::LuMapPinOff => &lucide::LU_MAP_PIN_OFF,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPen => &lucide::LU_MAP_PIN_PEN,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPlus => &lucide::LU_MAP_PIN_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPlusInside => &lucide::LU_MAP_PIN_PLUS_INSIDE,
            #[cfg(feature = "lucide")]
            Self::LuMapPinSearch => &lucide::LU_MAP_PIN_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuMapPinX => &lucide::LU_MAP_PIN_X,
            #[cfg(feature = "lucide")]
            Self::LuMapPinXInside => &lucide::LU_MAP_PIN_X_INSIDE,
            #[cfg(feature = "lucide")]
            Self::LuMapPinned => &lucide::LU_MAP_PINNED,
            #[cfg(feature = "lucide")]
            Self::LuMapPlus => &lucide::LU_MAP_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuMars => &lucide::LU_MARS,
            #[cfg(feature = "lucide")]
            Self::LuMaximize => &lucide::LU_MAXIMIZE,
            #[cfg(feature = "lucide")]
            Self::LuMaximize2 => &lucide::LU_MAXIMIZE_2,
            #[cfg(feature = "lucide")]
            Self::LuMedal => &lucide::LU_MEDAL,
            #[cfg(feature = "lucide")]
            Self::LuMegaphone => &lucide::LU_MEGAPHONE,
            #[cfg(feature = "lucide")]
            Self::LuMemoryStick => &lucide::LU_MEMORY_STICK,
            #[cfg(feature = "lucide")]
            Self::LuMenu => &lucide::LU_MENU,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircle => &lucide::LU_MESSAGE_CIRCLE,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleCheck => &lucide::LU_MESSAGE_CIRCLE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleCode => &lucide::LU_MESSAGE_CIRCLE_CODE,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleDashed => &lucide::LU_MESSAGE_CIRCLE_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleDashedCheck => &lucide::LU_MESSAGE_CIRCLE_DASHED_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleHeart => &lucide::LU_MESSAGE_CIRCLE_HEART,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleMore => &lucide::LU_MESSAGE_CIRCLE_MORE,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleOff => &lucide::LU_MESSAGE_CIRCLE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuMessageCirclePlus => &lucide::LU_MESSAGE_CIRCLE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleQuestionMark => &lucide::LU_MESSAGE_CIRCLE_QUESTION_MARK,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleReply => &lucide::LU_MESSAGE_CIRCLE_REPLY,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleWarning => &lucide::LU_MESSAGE_CIRCLE_WARNING,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleX => &lucide::LU_MESSAGE_CIRCLE_X,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquare => &lucide::LU_MESSAGE_SQUARE,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareCheck => &lucide::LU_MESSAGE_SQUARE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareCode => &lucide::LU_MESSAGE_SQUARE_CODE,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDashed => &lucide::LU_MESSAGE_SQUARE_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDiff => &lucide::LU_MESSAGE_SQUARE_DIFF,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDot => &lucide::LU_MESSAGE_SQUARE_DOT,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareHeart => &lucide::LU_MESSAGE_SQUARE_HEART,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareLock => &lucide::LU_MESSAGE_SQUARE_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareMore => &lucide::LU_MESSAGE_SQUARE_MORE,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareOff => &lucide::LU_MESSAGE_SQUARE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquarePlus => &lucide::LU_MESSAGE_SQUARE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareQuote => &lucide::LU_MESSAGE_SQUARE_QUOTE,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareReply => &lucide::LU_MESSAGE_SQUARE_REPLY,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareShare => &lucide::LU_MESSAGE_SQUARE_SHARE,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareText => &lucide::LU_MESSAGE_SQUARE_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareWarning => &lucide::LU_MESSAGE_SQUARE_WARNING,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareX => &lucide::LU_MESSAGE_SQUARE_X,
            #[cfg(feature = "lucide")]
            Self::LuMessagesCircle => &lucide::LU_MESSAGES_CIRCLE,
            #[cfg(feature = "lucide")]
            Self::LuMessagesSquare => &lucide::LU_MESSAGES_SQUARE,
            #[cfg(feature = "lucide")]
            Self::LuMic => &lucide::LU_MIC,
            #[cfg(feature = "lucide")]
            Self::LuMicAudioLines => &lucide::LU_MIC_AUDIO_LINES,
            #[cfg(feature = "lucide")]
            Self::LuMicOff => &lucide::LU_MIC_OFF,
            #[cfg(feature = "lucide")]
            Self::LuMicSignal => &lucide::LU_MIC_SIGNAL,
            #[cfg(feature = "lucide")]
            Self::LuMicVocal => &lucide::LU_MIC_VOCAL,
            #[cfg(feature = "lucide")]
            Self::LuMicrochip => &lucide::LU_MICROCHIP,
            #[cfg(feature = "lucide")]
            Self::LuMilestone => &lucide::LU_MILESTONE,
            #[cfg(feature = "lucide")]
            Self::LuMinimize => &lucide::LU_MINIMIZE,
            #[cfg(feature = "lucide")]
            Self::LuMinimize2 => &lucide::LU_MINIMIZE_2,
            #[cfg(feature = "lucide")]
            Self::LuMinus => &lucide::LU_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuMonitor => &lucide::LU_MONITOR,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCheck => &lucide::LU_MONITOR_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCloud => &lucide::LU_MONITOR_CLOUD,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCog => &lucide::LU_MONITOR_COG,
            #[cfg(feature = "lucide")]
            Self::LuMonitorDot => &lucide::LU_MONITOR_DOT,
            #[cfg(feature = "lucide")]
            Self::LuMonitorDown => &lucide::LU_MONITOR_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuMonitorOff => &lucide::LU_MONITOR_OFF,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPause => &lucide::LU_MONITOR_PAUSE,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPc => &lucide::LU_MONITOR_PC,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPlay => &lucide::LU_MONITOR_PLAY,
            #[cfg(feature = "lucide")]
            Self::LuMonitorSmartphone => &lucide::LU_MONITOR_SMARTPHONE,
            #[cfg(feature = "lucide")]
            Self::LuMonitorSpeaker => &lucide::LU_MONITOR_SPEAKER,
            #[cfg(feature = "lucide")]
            Self::LuMonitorStop => &lucide::LU_MONITOR_STOP,
            #[cfg(feature = "lucide")]
            Self::LuMonitorUp => &lucide::LU_MONITOR_UP,
            #[cfg(feature = "lucide")]
            Self::LuMonitorX => &lucide::LU_MONITOR_X,
            #[cfg(feature = "lucide")]
            Self::LuMoon => &lucide::LU_MOON,
            #[cfg(feature = "lucide")]
            Self::LuMoonStar => &lucide::LU_MOON_STAR,
            #[cfg(feature = "lucide")]
            Self::LuMountain => &lucide::LU_MOUNTAIN,
            #[cfg(feature = "lucide")]
            Self::LuMouse => &lucide::LU_MOUSE,
            #[cfg(feature = "lucide")]
            Self::LuMousePointer => &lucide::LU_MOUSE_POINTER,
            #[cfg(feature = "lucide")]
            Self::LuMousePointerClick => &lucide::LU_MOUSE_POINTER_CLICK,
            #[cfg(feature = "lucide")]
            Self::LuMove => &lucide::LU_MOVE,
            #[cfg(feature = "lucide")]
            Self::LuMoveDiagonal => &lucide::LU_MOVE_DIAGONAL,
            #[cfg(feature = "lucide")]
            Self::LuMoveDiagonal2 => &lucide::LU_MOVE_DIAGONAL_2,
            #[cfg(feature = "lucide")]
            Self::LuMoveDown => &lucide::LU_MOVE_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuMoveDownLeft => &lucide::LU_MOVE_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuMoveDownRight => &lucide::LU_MOVE_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuMoveHorizontal => &lucide::LU_MOVE_HORIZONTAL,
            #[cfg(feature = "lucide")]
            Self::LuMoveLeft => &lucide::LU_MOVE_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuMoveRight => &lucide::LU_MOVE_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuMoveUp => &lucide::LU_MOVE_UP,
            #[cfg(feature = "lucide")]
            Self::LuMoveUpLeft => &lucide::LU_MOVE_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuMoveUpRight => &lucide::LU_MOVE_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuMoveVertical => &lucide::LU_MOVE_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuMusic => &lucide::LU_MUSIC,
            #[cfg(feature = "lucide")]
            Self::LuMusic2 => &lucide::LU_MUSIC_2,
            #[cfg(feature = "lucide")]
            Self::LuMusic3 => &lucide::LU_MUSIC_3,
            #[cfg(feature = "lucide")]
            Self::LuMusic4 => &lucide::LU_MUSIC_4,
            #[cfg(feature = "lucide")]
            Self::LuNavigation => &lucide::LU_NAVIGATION,
            #[cfg(feature = "lucide")]
            Self::LuNavigation2 => &lucide::LU_NAVIGATION_2,
            #[cfg(feature = "lucide")]
            Self::LuNetwork => &lucide::LU_NETWORK,
            #[cfg(feature = "lucide")]
            Self::LuNfc => &lucide::LU_NFC,
            #[cfg(feature = "lucide")]
            Self::LuNotebookPen => &lucide::LU_NOTEBOOK_PEN,
            #[cfg(feature = "lucide")]
            Self::LuOctagon => &lucide::LU_OCTAGON,
            #[cfg(feature = "lucide")]
            Self::LuOctagonAlert => &lucide::LU_OCTAGON_ALERT,
            #[cfg(feature = "lucide")]
            Self::LuOctagonMinus => &lucide::LU_OCTAGON_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuOctagonPause => &lucide::LU_OCTAGON_PAUSE,
            #[cfg(feature = "lucide")]
            Self::LuOctagonX => &lucide::LU_OCTAGON_X,
            #[cfg(feature = "lucide")]
            Self::LuOrbit => &lucide::LU_ORBIT,
            #[cfg(feature = "lucide")]
            Self::LuPackage => &lucide::LU_PACKAGE,
            #[cfg(feature = "lucide")]
            Self::LuPackageCheck => &lucide::LU_PACKAGE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuPackageOpen => &lucide::LU_PACKAGE_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuPackagePlus => &lucide::LU_PACKAGE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuPackageSearch => &lucide::LU_PACKAGE_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuPackageX => &lucide::LU_PACKAGE_X,
            #[cfg(feature = "lucide")]
            Self::LuPaintBucket => &lucide::LU_PAINT_BUCKET,
            #[cfg(feature = "lucide")]
            Self::LuPaintbrush => &lucide::LU_PAINTBRUSH,
            #[cfg(feature = "lucide")]
            Self::LuPalette => &lucide::LU_PALETTE,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottom => &lucide::LU_PANEL_BOTTOM,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomClose => &lucide::LU_PANEL_BOTTOM_CLOSE,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomDashed => &lucide::LU_PANEL_BOTTOM_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomOpen => &lucide::LU_PANEL_BOTTOM_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeft => &lucide::LU_PANEL_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftClose => &lucide::LU_PANEL_LEFT_CLOSE,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftDashed => &lucide::LU_PANEL_LEFT_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftOpen => &lucide::LU_PANEL_LEFT_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftRightDashed => &lucide::LU_PANEL_LEFT_RIGHT_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelRight => &lucide::LU_PANEL_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightClose => &lucide::LU_PANEL_RIGHT_CLOSE,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightDashed => &lucide::LU_PANEL_RIGHT_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightOpen => &lucide::LU_PANEL_RIGHT_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuPanelTop => &lucide::LU_PANEL_TOP,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopBottomDashed => &lucide::LU_PANEL_TOP_BOTTOM_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopClose => &lucide::LU_PANEL_TOP_CLOSE,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopDashed => &lucide::LU_PANEL_TOP_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopOpen => &lucide::LU_PANEL_TOP_OPEN,
            #[cfg(feature = "lucide")]
            Self::LuPaperclip => &lucide::LU_PAPERCLIP,
            #[cfg(feature = "lucide")]
            Self::LuPartyPopper => &lucide::LU_PARTY_POPPER,
            #[cfg(feature = "lucide")]
            Self::LuPause => &lucide::LU_PAUSE,
            #[cfg(feature = "lucide")]
            Self::LuPawPrint => &lucide::LU_PAW_PRINT,
            #[cfg(feature = "lucide")]
            Self::LuPenTool => &lucide::LU_PEN_TOOL,
            #[cfg(feature = "lucide")]
            Self::LuPencil => &lucide::LU_PENCIL,
            #[cfg(feature = "lucide")]
            Self::LuPentagon => &lucide::LU_PENTAGON,
            #[cfg(feature = "lucide")]
            Self::LuPercent => &lucide::LU_PERCENT,
            #[cfg(feature = "lucide")]
            Self::LuPhilippinePeso => &lucide::LU_PHILIPPINE_PESO,
            #[cfg(feature = "lucide")]
            Self::LuPhone => &lucide::LU_PHONE,
            #[cfg(feature = "lucide")]
            Self::LuPhoneCall => &lucide::LU_PHONE_CALL,
            #[cfg(feature = "lucide")]
            Self::LuPhoneForwarded => &lucide::LU_PHONE_FORWARDED,
            #[cfg(feature = "lucide")]
            Self::LuPhoneIncoming => &lucide::LU_PHONE_INCOMING,
            #[cfg(feature = "lucide")]
            Self::LuPhoneMissed => &lucide::LU_PHONE_MISSED,
            #[cfg(feature = "lucide")]
            Self::LuPhoneOff => &lucide::LU_PHONE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuPiano => &lucide::LU_PIANO,
            #[cfg(feature = "lucide")]
            Self::LuPictureInPicture => &lucide::LU_PICTURE_IN_PICTURE,
            #[cfg(feature = "lucide")]
            Self::LuPiggyBank => &lucide::LU_PIGGY_BANK,
            #[cfg(feature = "lucide")]
            Self::LuPilcrow => &lucide::LU_PILCROW,
            #[cfg(feature = "lucide")]
            Self::LuPilcrowLeft => &lucide::LU_PILCROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuPilcrowRight => &lucide::LU_PILCROW_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuPill => &lucide::LU_PILL,
            #[cfg(feature = "lucide")]
            Self::LuPin => &lucide::LU_PIN,
            #[cfg(feature = "lucide")]
            Self::LuPinOff => &lucide::LU_PIN_OFF,
            #[cfg(feature = "lucide")]
            Self::LuPipette => &lucide::LU_PIPETTE,
            #[cfg(feature = "lucide")]
            Self::LuPlane => &lucide::LU_PLANE,
            #[cfg(feature = "lucide")]
            Self::LuPlay => &lucide::LU_PLAY,
            #[cfg(feature = "lucide")]
            Self::LuPlayOff => &lucide::LU_PLAY_OFF,
            #[cfg(feature = "lucide")]
            Self::LuPlug => &lucide::LU_PLUG,
            #[cfg(feature = "lucide")]
            Self::LuPlug2 => &lucide::LU_PLUG_2,
            #[cfg(feature = "lucide")]
            Self::LuPlugZap => &lucide::LU_PLUG_ZAP,
            #[cfg(feature = "lucide")]
            Self::LuPlus => &lucide::LU_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuPodcast => &lucide::LU_PODCAST,
            #[cfg(feature = "lucide")]
            Self::LuPoundSterling => &lucide::LU_POUND_STERLING,
            #[cfg(feature = "lucide")]
            Self::LuPower => &lucide::LU_POWER,
            #[cfg(feature = "lucide")]
            Self::LuPowerOff => &lucide::LU_POWER_OFF,
            #[cfg(feature = "lucide")]
            Self::LuPresentation => &lucide::LU_PRESENTATION,
            #[cfg(feature = "lucide")]
            Self::LuPrinter => &lucide::LU_PRINTER,
            #[cfg(feature = "lucide")]
            Self::LuPuzzle => &lucide::LU_PUZZLE,
            #[cfg(feature = "lucide")]
            Self::LuQrCode => &lucide::LU_QR_CODE,
            #[cfg(feature = "lucide")]
            Self::LuQuote => &lucide::LU_QUOTE,
            #[cfg(feature = "lucide")]
            Self::LuRabbit => &lucide::LU_RABBIT,
            #[cfg(feature = "lucide")]
            Self::LuRadar => &lucide::LU_RADAR,
            #[cfg(feature = "lucide")]
            Self::LuRadio => &lucide::LU_RADIO,
            #[cfg(feature = "lucide")]
            Self::LuRadioOff => &lucide::LU_RADIO_OFF,
            #[cfg(feature = "lucide")]
            Self::LuRadioReceiver => &lucide::LU_RADIO_RECEIVER,
            #[cfg(feature = "lucide")]
            Self::LuRainbow => &lucide::LU_RAINBOW,
            #[cfg(feature = "lucide")]
            Self::LuReceipt => &lucide::LU_RECEIPT,
            #[cfg(feature = "lucide")]
            Self::LuReceiptText => &lucide::LU_RECEIPT_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuRecycle => &lucide::LU_RECYCLE,
            #[cfg(feature = "lucide")]
            Self::LuRedo => &lucide::LU_REDO,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCcw => &lucide::LU_REFRESH_CCW,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCcwDot => &lucide::LU_REFRESH_CCW_DOT,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCw => &lucide::LU_REFRESH_CW,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCwOff => &lucide::LU_REFRESH_CW_OFF,
            #[cfg(feature = "lucide")]
            Self::LuRegex => &lucide::LU_REGEX,
            #[cfg(feature = "lucide")]
            Self::LuRemoveFormatting => &lucide::LU_REMOVE_FORMATTING,
            #[cfg(feature = "lucide")]
            Self::LuRepeat => &lucide::LU_REPEAT,
            #[cfg(feature = "lucide")]
            Self::LuRepeat1 => &lucide::LU_REPEAT_1,
            #[cfg(feature = "lucide")]
            Self::LuRepeat2 => &lucide::LU_REPEAT_2,
            #[cfg(feature = "lucide")]
            Self::LuReply => &lucide::LU_REPLY,
            #[cfg(feature = "lucide")]
            Self::LuReplyAll => &lucide::LU_REPLY_ALL,
            #[cfg(feature = "lucide")]
            Self::LuRewind => &lucide::LU_REWIND,
            #[cfg(feature = "lucide")]
            Self::LuRocket => &lucide::LU_ROCKET,
            #[cfg(feature = "lucide")]
            Self::LuRotateCcw => &lucide::LU_ROTATE_CCW,
            #[cfg(feature = "lucide")]
            Self::LuRotateCw => &lucide::LU_ROTATE_CW,
            #[cfg(feature = "lucide")]
            Self::LuRoute => &lucide::LU_ROUTE,
            #[cfg(feature = "lucide")]
            Self::LuRouteOff => &lucide::LU_ROUTE_OFF,
            #[cfg(feature = "lucide")]
            Self::LuRouter => &lucide::LU_ROUTER,
            #[cfg(feature = "lucide")]
            Self::LuRows2 => &lucide::LU_ROWS_2,
            #[cfg(feature = "lucide")]
            Self::LuRows3 => &lucide::LU_ROWS_3,
            #[cfg(feature = "lucide")]
            Self::LuRows4 => &lucide::LU_ROWS_4,
            #[cfg(feature = "lucide")]
            Self::LuRss => &lucide::LU_RSS,
            #[cfg(feature = "lucide")]
            Self::LuRuler => &lucide::LU_RULER,
            #[cfg(feature = "lucide")]
            Self::LuRussianRuble => &lucide::LU_RUSSIAN_RUBLE,
            #[cfg(feature = "lucide")]
            Self::LuSaudiRiyal => &lucide::LU_SAUDI_RIYAL,
            #[cfg(feature = "lucide")]
            Self::LuSave => &lucide::LU_SAVE,
            #[cfg(feature = "lucide")]
            Self::LuScan => &lucide::LU_SCAN,
            #[cfg(feature = "lucide")]
            Self::LuScanLine => &lucide::LU_SCAN_LINE,
            #[cfg(feature = "lucide")]
            Self::LuScanQrCode => &lucide::LU_SCAN_QR_CODE,
            #[cfg(feature = "lucide")]
            Self::LuSchool => &lucide::LU_SCHOOL,
            #[cfg(feature = "lucide")]
            Self::LuScissors => &lucide::LU_SCISSORS,
            #[cfg(feature = "lucide")]
            Self::LuScreenShare => &lucide::LU_SCREEN_SHARE,
            #[cfg(feature = "lucide")]
            Self::LuScrollText => &lucide::LU_SCROLL_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuSearch => &lucide::LU_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuSearchX => &lucide::LU_SEARCH_X,
            #[cfg(feature = "lucide")]
            Self::LuSend => &lucide::LU_SEND,
            #[cfg(feature = "lucide")]
            Self::LuSendHorizontal => &lucide::LU_SEND_HORIZONTAL,
            #[cfg(feature = "lucide")]
            Self::LuServer => &lucide::LU_SERVER,
            #[cfg(feature = "lucide")]
            Self::LuServerCog => &lucide::LU_SERVER_COG,
            #[cfg(feature = "lucide")]
            Self::LuServerCrash => &lucide::LU_SERVER_CRASH,
            #[cfg(feature = "lucide")]
            Self::LuServerOff => &lucide::LU_SERVER_OFF,
            #[cfg(feature = "lucide")]
            Self::LuServerPlus => &lucide::LU_SERVER_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuSettings => &lucide::LU_SETTINGS,
            #[cfg(feature = "lucide")]
            Self::LuShapes => &lucide::LU_SHAPES,
            #[cfg(feature = "lucide")]
            Self::LuShare => &lucide::LU_SHARE,
            #[cfg(feature = "lucide")]
            Self::LuShield => &lucide::LU_SHIELD,
            #[cfg(feature = "lucide")]
            Self::LuShieldAlert => &lucide::LU_SHIELD_ALERT,
            #[cfg(feature = "lucide")]
            Self::LuShieldBan => &lucide::LU_SHIELD_BAN,
            #[cfg(feature = "lucide")]
            Self::LuShieldCheck => &lucide::LU_SHIELD_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuShieldCog => &lucide::LU_SHIELD_COG,
            #[cfg(feature = "lucide")]
            Self::LuShieldCogCorner => &lucide::LU_SHIELD_COG_CORNER,
            #[cfg(feature = "lucide")]
            Self::LuShieldEllipsis => &lucide::LU_SHIELD_ELLIPSIS,
            #[cfg(feature = "lucide")]
            Self::LuShieldHalf => &lucide::LU_SHIELD_HALF,
            #[cfg(feature = "lucide")]
            Self::LuShieldKeyhole => &lucide::LU_SHIELD_KEYHOLE,
            #[cfg(feature = "lucide")]
            Self::LuShieldLock => &lucide::LU_SHIELD_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuShieldMinus => &lucide::LU_SHIELD_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuShieldOff => &lucide::LU_SHIELD_OFF,
            #[cfg(feature = "lucide")]
            Self::LuShieldPlus => &lucide::LU_SHIELD_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuShieldQuestionMark => &lucide::LU_SHIELD_QUESTION_MARK,
            #[cfg(feature = "lucide")]
            Self::LuShieldUser => &lucide::LU_SHIELD_USER,
            #[cfg(feature = "lucide")]
            Self::LuShieldX => &lucide::LU_SHIELD_X,
            #[cfg(feature = "lucide")]
            Self::LuShoppingBag => &lucide::LU_SHOPPING_BAG,
            #[cfg(feature = "lucide")]
            Self::LuShoppingBasket => &lucide::LU_SHOPPING_BASKET,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCart => &lucide::LU_SHOPPING_CART,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCartMinus => &lucide::LU_SHOPPING_CART_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCartPlus => &lucide::LU_SHOPPING_CART_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuShrink => &lucide::LU_SHRINK,
            #[cfg(feature = "lucide")]
            Self::LuShuffle => &lucide::LU_SHUFFLE,
            #[cfg(feature = "lucide")]
            Self::LuSigma => &lucide::LU_SIGMA,
            #[cfg(feature = "lucide")]
            Self::LuSignal => &lucide::LU_SIGNAL,
            #[cfg(feature = "lucide")]
            Self::LuSignalHigh => &lucide::LU_SIGNAL_HIGH,
            #[cfg(feature = "lucide")]
            Self::LuSignalLow => &lucide::LU_SIGNAL_LOW,
            #[cfg(feature = "lucide")]
            Self::LuSignalMedium => &lucide::LU_SIGNAL_MEDIUM,
            #[cfg(feature = "lucide")]
            Self::LuSignalZero => &lucide::LU_SIGNAL_ZERO,
            #[cfg(feature = "lucide")]
            Self::LuSignature => &lucide::LU_SIGNATURE,
            #[cfg(feature = "lucide")]
            Self::LuSignpost => &lucide::LU_SIGNPOST,
            #[cfg(feature = "lucide")]
            Self::LuSignpostBig => &lucide::LU_SIGNPOST_BIG,
            #[cfg(feature = "lucide")]
            Self::LuSiren => &lucide::LU_SIREN,
            #[cfg(feature = "lucide")]
            Self::LuSkipBack => &lucide::LU_SKIP_BACK,
            #[cfg(feature = "lucide")]
            Self::LuSkipForward => &lucide::LU_SKIP_FORWARD,
            #[cfg(feature = "lucide")]
            Self::LuSlidersHorizontal => &lucide::LU_SLIDERS_HORIZONTAL,
            #[cfg(feature = "lucide")]
            Self::LuSmartphone => &lucide::LU_SMARTPHONE,
            #[cfg(feature = "lucide")]
            Self::LuSmartphoneCharging => &lucide::LU_SMARTPHONE_CHARGING,
            #[cfg(feature = "lucide")]
            Self::LuSmartphoneNfc => &lucide::LU_SMARTPHONE_NFC,
            #[cfg(feature = "lucide")]
            Self::LuSnowflake => &lucide::LU_SNOWFLAKE,
            #[cfg(feature = "lucide")]
            Self::LuSparkles => &lucide::LU_SPARKLES,
            #[cfg(feature = "lucide")]
            Self::LuSpeaker => &lucide::LU_SPEAKER,
            #[cfg(feature = "lucide")]
            Self::LuSpellCheck => &lucide::LU_SPELL_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuSprayCan => &lucide::LU_SPRAY_CAN,
            #[cfg(feature = "lucide")]
            Self::LuSprout => &lucide::LU_SPROUT,
            #[cfg(feature = "lucide")]
            Self::LuSquare => &lucide::LU_SQUARE,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDown => &lucide::LU_SQUARE_ARROW_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDownLeft => &lucide::LU_SQUARE_ARROW_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDownRight => &lucide::LU_SQUARE_ARROW_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowLeft => &lucide::LU_SQUARE_ARROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutDownLeft => &lucide::LU_SQUARE_ARROW_OUT_DOWN_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutDownRight => &lucide::LU_SQUARE_ARROW_OUT_DOWN_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutUpLeft => &lucide::LU_SQUARE_ARROW_OUT_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutUpRight => &lucide::LU_SQUARE_ARROW_OUT_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRight => &lucide::LU_SQUARE_ARROW_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRightEnter => &lucide::LU_SQUARE_ARROW_RIGHT_ENTER,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRightExit => &lucide::LU_SQUARE_ARROW_RIGHT_EXIT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUp => &lucide::LU_SQUARE_ARROW_UP,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUpLeft => &lucide::LU_SQUARE_ARROW_UP_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUpRight => &lucide::LU_SQUARE_ARROW_UP_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareCheck => &lucide::LU_SQUARE_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuSquareCheckBig => &lucide::LU_SQUARE_CHECK_BIG,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronDown => &lucide::LU_SQUARE_CHEVRON_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronLeft => &lucide::LU_SQUARE_CHEVRON_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronRight => &lucide::LU_SQUARE_CHEVRON_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronUp => &lucide::LU_SQUARE_CHEVRON_UP,
            #[cfg(feature = "lucide")]
            Self::LuSquareCode => &lucide::LU_SQUARE_CODE,
            #[cfg(feature = "lucide")]
            Self::LuSquareDashed => &lucide::LU_SQUARE_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuSquareDot => &lucide::LU_SQUARE_DOT,
            #[cfg(feature = "lucide")]
            Self::LuSquareMinus => &lucide::LU_SQUARE_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuSquarePause => &lucide::LU_SQUARE_PAUSE,
            #[cfg(feature = "lucide")]
            Self::LuSquarePen => &lucide::LU_SQUARE_PEN,
            #[cfg(feature = "lucide")]
            Self::LuSquarePlay => &lucide::LU_SQUARE_PLAY,
            #[cfg(feature = "lucide")]
            Self::LuSquarePlus => &lucide::LU_SQUARE_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuSquareSlash => &lucide::LU_SQUARE_SLASH,
            #[cfg(feature = "lucide")]
            Self::LuSquareStop => &lucide::LU_SQUARE_STOP,
            #[cfg(feature = "lucide")]
            Self::LuSquareTerminal => &lucide::LU_SQUARE_TERMINAL,
            #[cfg(feature = "lucide")]
            Self::LuSquareUser => &lucide::LU_SQUARE_USER,
            #[cfg(feature = "lucide")]
            Self::LuSquareUserRound => &lucide::LU_SQUARE_USER_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuSquareX => &lucide::LU_SQUARE_X,
            #[cfg(feature = "lucide")]
            Self::LuStamp => &lucide::LU_STAMP,
            #[cfg(feature = "lucide")]
            Self::LuStar => &lucide::LU_STAR,
            #[cfg(feature = "lucide")]
            Self::LuStarCheck => &lucide::LU_STAR_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuStarHalf => &lucide::LU_STAR_HALF,
            #[cfg(feature = "lucide")]
            Self::LuStarMinus => &lucide::LU_STAR_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuStarOff => &lucide::LU_STAR_OFF,
            #[cfg(feature = "lucide")]
            Self::LuStarPlus => &lucide::LU_STAR_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuStarX => &lucide::LU_STAR_X,
            #[cfg(feature = "lucide")]
            Self::LuStepBack => &lucide::LU_STEP_BACK,
            #[cfg(feature = "lucide")]
            Self::LuStepForward => &lucide::LU_STEP_FORWARD,
            #[cfg(feature = "lucide")]
            Self::LuStethoscope => &lucide::LU_STETHOSCOPE,
            #[cfg(feature = "lucide")]
            Self::LuStickyNote => &lucide::LU_STICKY_NOTE,
            #[cfg(feature = "lucide")]
            Self::LuStore => &lucide::LU_STORE,
            #[cfg(feature = "lucide")]
            Self::LuStrikethrough => &lucide::LU_STRIKETHROUGH,
            #[cfg(feature = "lucide")]
            Self::LuSubscript => &lucide::LU_SUBSCRIPT,
            #[cfg(feature = "lucide")]
            Self::LuSun => &lucide::LU_SUN,
            #[cfg(feature = "lucide")]
            Self::LuSunDim => &lucide::LU_SUN_DIM,
            #[cfg(feature = "lucide")]
            Self::LuSunMedium => &lucide::LU_SUN_MEDIUM,
            #[cfg(feature = "lucide")]
            Self::LuSunMoon => &lucide::LU_SUN_MOON,
            #[cfg(feature = "lucide")]
            Self::LuSunSnow => &lucide::LU_SUN_SNOW,
            #[cfg(feature = "lucide")]
            Self::LuSunrise => &lucide::LU_SUNRISE,
            #[cfg(feature = "lucide")]
            Self::LuSunset => &lucide::LU_SUNSET,
            #[cfg(feature = "lucide")]
            Self::LuSuperscript => &lucide::LU_SUPERSCRIPT,
            #[cfg(feature = "lucide")]
            Self::LuSwissFranc => &lucide::LU_SWISS_FRANC,
            #[cfg(feature = "lucide")]
            Self::LuSwords => &lucide::LU_SWORDS,
            #[cfg(feature = "lucide")]
            Self::LuTable => &lucide::LU_TABLE,
            #[cfg(feature = "lucide")]
            Self::LuTablet => &lucide::LU_TABLET,
            #[cfg(feature = "lucide")]
            Self::LuTag => &lucide::LU_TAG,
            #[cfg(feature = "lucide")]
            Self::LuTagPlus => &lucide::LU_TAG_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuTagX => &lucide::LU_TAG_X,
            #[cfg(feature = "lucide")]
            Self::LuTags => &lucide::LU_TAGS,
            #[cfg(feature = "lucide")]
            Self::LuTarget => &lucide::LU_TARGET,
            #[cfg(feature = "lucide")]
            Self::LuTelescope => &lucide::LU_TELESCOPE,
            #[cfg(feature = "lucide")]
            Self::LuTent => &lucide::LU_TENT,
            #[cfg(feature = "lucide")]
            Self::LuTerminal => &lucide::LU_TERMINAL,
            #[cfg(feature = "lucide")]
            Self::LuTextCursor => &lucide::LU_TEXT_CURSOR,
            #[cfg(feature = "lucide")]
            Self::LuTextInitial => &lucide::LU_TEXT_INITIAL,
            #[cfg(feature = "lucide")]
            Self::LuTextQuote => &lucide::LU_TEXT_QUOTE,
            #[cfg(feature = "lucide")]
            Self::LuTextSearch => &lucide::LU_TEXT_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuThermometer => &lucide::LU_THERMOMETER,
            #[cfg(feature = "lucide")]
            Self::LuThermometerSun => &lucide::LU_THERMOMETER_SUN,
            #[cfg(feature = "lucide")]
            Self::LuThumbsDown => &lucide::LU_THUMBS_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuThumbsUp => &lucide::LU_THUMBS_UP,
            #[cfg(feature = "lucide")]
            Self::LuTicket => &lucide::LU_TICKET,
            #[cfg(feature = "lucide")]
            Self::LuTicketCheck => &lucide::LU_TICKET_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuTicketMinus => &lucide::LU_TICKET_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuTicketPercent => &lucide::LU_TICKET_PERCENT,
            #[cfg(feature = "lucide")]
            Self::LuTicketPlus => &lucide::LU_TICKET_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuTicketSlash => &lucide::LU_TICKET_SLASH,
            #[cfg(feature = "lucide")]
            Self::LuTicketX => &lucide::LU_TICKET_X,
            #[cfg(feature = "lucide")]
            Self::LuTimer => &lucide::LU_TIMER,
            #[cfg(feature = "lucide")]
            Self::LuTimerOff => &lucide::LU_TIMER_OFF,
            #[cfg(feature = "lucide")]
            Self::LuTimerReset => &lucide::LU_TIMER_RESET,
            #[cfg(feature = "lucide")]
            Self::LuToggleLeft => &lucide::LU_TOGGLE_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuToggleRight => &lucide::LU_TOGGLE_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuTornado => &lucide::LU_TORNADO,
            #[cfg(feature = "lucide")]
            Self::LuTrafficCone => &lucide::LU_TRAFFIC_CONE,
            #[cfg(feature = "lucide")]
            Self::LuTrash => &lucide::LU_TRASH,
            #[cfg(feature = "lucide")]
            Self::LuTrash2 => &lucide::LU_TRASH_2,
            #[cfg(feature = "lucide")]
            Self::LuTrendingDown => &lucide::LU_TRENDING_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuTrendingUp => &lucide::LU_TRENDING_UP,
            #[cfg(feature = "lucide")]
            Self::LuTrendingUpDown => &lucide::LU_TRENDING_UP_DOWN,
            #[cfg(feature = "lucide")]
            Self::LuTriangle => &lucide::LU_TRIANGLE,
            #[cfg(feature = "lucide")]
            Self::LuTriangleAlert => &lucide::LU_TRIANGLE_ALERT,
            #[cfg(feature = "lucide")]
            Self::LuTriangleDashed => &lucide::LU_TRIANGLE_DASHED,
            #[cfg(feature = "lucide")]
            Self::LuTriangleRight => &lucide::LU_TRIANGLE_RIGHT,
            #[cfg(feature = "lucide")]
            Self::LuTrophy => &lucide::LU_TROPHY,
            #[cfg(feature = "lucide")]
            Self::LuTruck => &lucide::LU_TRUCK,
            #[cfg(feature = "lucide")]
            Self::LuTurkishLira => &lucide::LU_TURKISH_LIRA,
            #[cfg(feature = "lucide")]
            Self::LuTv => &lucide::LU_TV,
            #[cfg(feature = "lucide")]
            Self::LuTvMinimal => &lucide::LU_TV_MINIMAL,
            #[cfg(feature = "lucide")]
            Self::LuTwitter => &lucide::LU_TWITTER,
            #[cfg(feature = "lucide")]
            Self::LuType => &lucide::LU_TYPE,
            #[cfg(feature = "lucide")]
            Self::LuUmbrella => &lucide::LU_UMBRELLA,
            #[cfg(feature = "lucide")]
            Self::LuUnderline => &lucide::LU_UNDERLINE,
            #[cfg(feature = "lucide")]
            Self::LuUndo => &lucide::LU_UNDO,
            #[cfg(feature = "lucide")]
            Self::LuUnfoldVertical => &lucide::LU_UNFOLD_VERTICAL,
            #[cfg(feature = "lucide")]
            Self::LuUniversity => &lucide::LU_UNIVERSITY,
            #[cfg(feature = "lucide")]
            Self::LuUnlink => &lucide::LU_UNLINK,
            #[cfg(feature = "lucide")]
            Self::LuUpload => &lucide::LU_UPLOAD,
            #[cfg(feature = "lucide")]
            Self::LuUsb => &lucide::LU_USB,
            #[cfg(feature = "lucide")]
            Self::LuUser => &lucide::LU_USER,
            #[cfg(feature = "lucide")]
            Self::LuUserCheck => &lucide::LU_USER_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuUserCog => &lucide::LU_USER_COG,
            #[cfg(feature = "lucide")]
            Self::LuUserGroup => &lucide::LU_USER_GROUP,
            #[cfg(feature = "lucide")]
            Self::LuUserKey => &lucide::LU_USER_KEY,
            #[cfg(feature = "lucide")]
            Self::LuUserLock => &lucide::LU_USER_LOCK,
            #[cfg(feature = "lucide")]
            Self::LuUserMinus => &lucide::LU_USER_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuUserPen => &lucide::LU_USER_PEN,
            #[cfg(feature = "lucide")]
            Self::LuUserPlus => &lucide::LU_USER_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuUserRound => &lucide::LU_USER_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundArrowLeft => &lucide::LU_USER_ROUND_ARROW_LEFT,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundCheck => &lucide::LU_USER_ROUND_CHECK,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundCog => &lucide::LU_USER_ROUND_COG,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundGroup => &lucide::LU_USER_ROUND_GROUP,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundKey => &lucide::LU_USER_ROUND_KEY,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundMinus => &lucide::LU_USER_ROUND_MINUS,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundPen => &lucide::LU_USER_ROUND_PEN,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundPlus => &lucide::LU_USER_ROUND_PLUS,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundSearch => &lucide::LU_USER_ROUND_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundX => &lucide::LU_USER_ROUND_X,
            #[cfg(feature = "lucide")]
            Self::LuUserSearch => &lucide::LU_USER_SEARCH,
            #[cfg(feature = "lucide")]
            Self::LuUserShield => &lucide::LU_USER_SHIELD,
            #[cfg(feature = "lucide")]
            Self::LuUserStar => &lucide::LU_USER_STAR,
            #[cfg(feature = "lucide")]
            Self::LuUserX => &lucide::LU_USER_X,
            #[cfg(feature = "lucide")]
            Self::LuUsers => &lucide::LU_USERS,
            #[cfg(feature = "lucide")]
            Self::LuUsersRound => &lucide::LU_USERS_ROUND,
            #[cfg(feature = "lucide")]
            Self::LuUtensils => &lucide::LU_UTENSILS,
            #[cfg(feature = "lucide")]
            Self::LuVariable => &lucide::LU_VARIABLE,
            #[cfg(feature = "lucide")]
            Self::LuVault => &lucide::LU_VAULT,
            #[cfg(feature = "lucide")]
            Self::LuVenus => &lucide::LU_VENUS,
            #[cfg(feature = "lucide")]
            Self::LuVideo => &lucide::LU_VIDEO,
            #[cfg(feature = "lucide")]
            Self::LuVideoOff => &lucide::LU_VIDEO_OFF,
            #[cfg(feature = "lucide")]
            Self::LuVolume => &lucide::LU_VOLUME,
            #[cfg(feature = "lucide")]
            Self::LuVolume1 => &lucide::LU_VOLUME_1,
            #[cfg(feature = "lucide")]
            Self::LuVolume2 => &lucide::LU_VOLUME_2,
            #[cfg(feature = "lucide")]
            Self::LuVolumeOff => &lucide::LU_VOLUME_OFF,
            #[cfg(feature = "lucide")]
            Self::LuVolumeX => &lucide::LU_VOLUME_X,
            #[cfg(feature = "lucide")]
            Self::LuWallet => &lucide::LU_WALLET,
            #[cfg(feature = "lucide")]
            Self::LuWalletCards => &lucide::LU_WALLET_CARDS,
            #[cfg(feature = "lucide")]
            Self::LuWalletMinimal => &lucide::LU_WALLET_MINIMAL,
            #[cfg(feature = "lucide")]
            Self::LuWandSparkles => &lucide::LU_WAND_SPARKLES,
            #[cfg(feature = "lucide")]
            Self::LuWarehouse => &lucide::LU_WAREHOUSE,
            #[cfg(feature = "lucide")]
            Self::LuWatch => &lucide::LU_WATCH,
            #[cfg(feature = "lucide")]
            Self::LuWaypoints => &lucide::LU_WAYPOINTS,
            #[cfg(feature = "lucide")]
            Self::LuWebcam => &lucide::LU_WEBCAM,
            #[cfg(feature = "lucide")]
            Self::LuWebcamOff => &lucide::LU_WEBCAM_OFF,
            #[cfg(feature = "lucide")]
            Self::LuWebhook => &lucide::LU_WEBHOOK,
            #[cfg(feature = "lucide")]
            Self::LuWebhookOff => &lucide::LU_WEBHOOK_OFF,
            #[cfg(feature = "lucide")]
            Self::LuWifi => &lucide::LU_WIFI,
            #[cfg(feature = "lucide")]
            Self::LuWifiCog => &lucide::LU_WIFI_COG,
            #[cfg(feature = "lucide")]
            Self::LuWifiHigh => &lucide::LU_WIFI_HIGH,
            #[cfg(feature = "lucide")]
            Self::LuWifiLow => &lucide::LU_WIFI_LOW,
            #[cfg(feature = "lucide")]
            Self::LuWifiOff => &lucide::LU_WIFI_OFF,
            #[cfg(feature = "lucide")]
            Self::LuWifiPen => &lucide::LU_WIFI_PEN,
            #[cfg(feature = "lucide")]
            Self::LuWifiSync => &lucide::LU_WIFI_SYNC,
            #[cfg(feature = "lucide")]
            Self::LuWifiZero => &lucide::LU_WIFI_ZERO,
            #[cfg(feature = "lucide")]
            Self::LuWind => &lucide::LU_WIND,
            #[cfg(feature = "lucide")]
            Self::LuWorkflow => &lucide::LU_WORKFLOW,
            #[cfg(feature = "lucide")]
            Self::LuWrapText => &lucide::LU_WRAP_TEXT,
            #[cfg(feature = "lucide")]
            Self::LuWrench => &lucide::LU_WRENCH,
            #[cfg(feature = "lucide")]
            Self::LuX => &lucide::LU_X,
            #[cfg(feature = "lucide")]
            Self::LuZap => &lucide::LU_ZAP,
            #[cfg(feature = "lucide")]
            Self::LuZoomIn => &lucide::LU_ZOOM_IN,
            #[cfg(feature = "lucide")]
            Self::LuZoomOut => &lucide::LU_ZOOM_OUT,
            #[cfg(feature = "huge")]
            Self::HuActivity => &huge::HU_ACTIVITY,
            #[cfg(feature = "huge")]
            Self::HuAdd01 => &huge::HU_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuAddCircle => &huge::HU_ADD_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuAddSquare => &huge::HU_ADD_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuAlert02 => &huge::HU_ALERT_0_2,
            #[cfg(feature = "huge")]
            Self::HuAlertCircle => &huge::HU_ALERT_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuAlertDiamond => &huge::HU_ALERT_DIAMOND,
            #[cfg(feature = "huge")]
            Self::HuAlertSquare => &huge::HU_ALERT_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuAnalytics01 => &huge::HU_ANALYTICS_0_1,
            #[cfg(feature = "huge")]
            Self::HuAnalyticsDown => &huge::HU_ANALYTICS_DOWN,
            #[cfg(feature = "huge")]
            Self::HuAnalyticsUp => &huge::HU_ANALYTICS_UP,
            #[cfg(feature = "huge")]
            Self::HuAngry => &huge::HU_ANGRY,
            #[cfg(feature = "huge")]
            Self::HuApi => &huge::HU_API,
            #[cfg(feature = "huge")]
            Self::HuApple => &huge::HU_APPLE,
            #[cfg(feature = "huge")]
            Self::HuApple01 => &huge::HU_APPLE_0_1,
            #[cfg(feature = "huge")]
            Self::HuAppleFinder => &huge::HU_APPLE_FINDER,
            #[cfg(feature = "huge")]
            Self::HuAppleIntelligence => &huge::HU_APPLE_INTELLIGENCE,
            #[cfg(feature = "huge")]
            Self::HuAppleMusic => &huge::HU_APPLE_MUSIC,
            #[cfg(feature = "huge")]
            Self::HuAppleNews => &huge::HU_APPLE_NEWS,
            #[cfg(feature = "huge")]
            Self::HuAppleReminder => &huge::HU_APPLE_REMINDER,
            #[cfg(feature = "huge")]
            Self::HuAppleStocks => &huge::HU_APPLE_STOCKS,
            #[cfg(feature = "huge")]
            Self::HuAppleVisionPro => &huge::HU_APPLE_VISION_PRO,
            #[cfg(feature = "huge")]
            Self::HuArrowAllDirection => &huge::HU_ARROW_ALL_DIRECTION,
            #[cfg(feature = "huge")]
            Self::HuArrowDown02 => &huge::HU_ARROW_DOWN_0_2,
            #[cfg(feature = "huge")]
            Self::HuArrowDownDouble => &huge::HU_ARROW_DOWN_DOUBLE,
            #[cfg(feature = "huge")]
            Self::HuArrowDownLeft01 => &huge::HU_ARROW_DOWN_LEFT_0_1,
            #[cfg(feature = "huge")]
            Self::HuArrowDownRight01 => &huge::HU_ARROW_DOWN_RIGHT_0_1,
            #[cfg(feature = "huge")]
            Self::HuArrowDownToLine => &huge::HU_ARROW_DOWN_TO_LINE,
            #[cfg(feature = "huge")]
            Self::HuArrowLeft02 => &huge::HU_ARROW_LEFT_0_2,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftDouble => &huge::HU_ARROW_LEFT_DOUBLE,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftRight => &huge::HU_ARROW_LEFT_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftToLine => &huge::HU_ARROW_LEFT_TO_LINE,
            #[cfg(feature = "huge")]
            Self::HuArrowRight02 => &huge::HU_ARROW_RIGHT_0_2,
            #[cfg(feature = "huge")]
            Self::HuArrowRightDouble => &huge::HU_ARROW_RIGHT_DOUBLE,
            #[cfg(feature = "huge")]
            Self::HuArrowUp02 => &huge::HU_ARROW_UP_0_2,
            #[cfg(feature = "huge")]
            Self::HuArrowUpDouble => &huge::HU_ARROW_UP_DOUBLE,
            #[cfg(feature = "huge")]
            Self::HuArrowUpDown => &huge::HU_ARROW_UP_DOWN,
            #[cfg(feature = "huge")]
            Self::HuArrowUpLeft01 => &huge::HU_ARROW_UP_LEFT_0_1,
            #[cfg(feature = "huge")]
            Self::HuArrowUpRight01 => &huge::HU_ARROW_UP_RIGHT_0_1,
            #[cfg(feature = "huge")]
            Self::HuArrowUpToLine => &huge::HU_ARROW_UP_TO_LINE,
            #[cfg(feature = "huge")]
            Self::HuAttachment01 => &huge::HU_ATTACHMENT_0_1,
            #[cfg(feature = "huge")]
            Self::HuAward01 => &huge::HU_AWARD_0_1,
            #[cfg(feature = "huge")]
            Self::HuBackward01 => &huge::HU_BACKWARD_0_1,
            #[cfg(feature = "huge")]
            Self::HuBadgeAlert => &huge::HU_BADGE_ALERT,
            #[cfg(feature = "huge")]
            Self::HuBadgeCheck => &huge::HU_BADGE_CHECK,
            #[cfg(feature = "huge")]
            Self::HuBadgeInfo => &huge::HU_BADGE_INFO,
            #[cfg(feature = "huge")]
            Self::HuBadgeMinus => &huge::HU_BADGE_MINUS,
            #[cfg(feature = "huge")]
            Self::HuBadgePlus => &huge::HU_BADGE_PLUS,
            #[cfg(feature = "huge")]
            Self::HuBadgeQuestionMark => &huge::HU_BADGE_QUESTION_MARK,
            #[cfg(feature = "huge")]
            Self::HuBadgeX => &huge::HU_BADGE_X,
            #[cfg(feature = "huge")]
            Self::HuBank => &huge::HU_BANK,
            #[cfg(feature = "huge")]
            Self::HuBarcode => &huge::HU_BARCODE,
            #[cfg(feature = "huge")]
            Self::HuBehance02 => &huge::HU_BEHANCE_0_2,
            #[cfg(feature = "huge")]
            Self::HuBellDot => &huge::HU_BELL_DOT,
            #[cfg(feature = "huge")]
            Self::HuBellMinus => &huge::HU_BELL_MINUS,
            #[cfg(feature = "huge")]
            Self::HuBellPlus => &huge::HU_BELL_PLUS,
            #[cfg(feature = "huge")]
            Self::HuBellRing => &huge::HU_BELL_RING,
            #[cfg(feature = "huge")]
            Self::HuBlocks => &huge::HU_BLOCKS,
            #[cfg(feature = "huge")]
            Self::HuBlogger => &huge::HU_BLOGGER,
            #[cfg(feature = "huge")]
            Self::HuBluesky => &huge::HU_BLUESKY,
            #[cfg(feature = "huge")]
            Self::HuBook01 => &huge::HU_BOOK_0_1,
            #[cfg(feature = "huge")]
            Self::HuBookOpen01 => &huge::HU_BOOK_OPEN_0_1,
            #[cfg(feature = "huge")]
            Self::HuBookmark => &huge::HU_BOOKMARK,
            #[cfg(feature = "huge")]
            Self::HuBookmarkCheck => &huge::HU_BOOKMARK_CHECK,
            #[cfg(feature = "huge")]
            Self::HuBookmarkMinus => &huge::HU_BOOKMARK_MINUS,
            #[cfg(feature = "huge")]
            Self::HuBookmarkRemove => &huge::HU_BOOKMARK_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuBot => &huge::HU_BOT,
            #[cfg(feature = "huge")]
            Self::HuBotOff => &huge::HU_BOT_OFF,
            #[cfg(feature = "huge")]
            Self::HuBraces => &huge::HU_BRACES,
            #[cfg(feature = "huge")]
            Self::HuBriefcase01 => &huge::HU_BRIEFCASE_0_1,
            #[cfg(feature = "huge")]
            Self::HuBrowser => &huge::HU_BROWSER,
            #[cfg(feature = "huge")]
            Self::HuBug01 => &huge::HU_BUG_0_1,
            #[cfg(feature = "huge")]
            Self::HuBuilding01 => &huge::HU_BUILDING_0_1,
            #[cfg(feature = "huge")]
            Self::HuCalculator => &huge::HU_CALCULATOR,
            #[cfg(feature = "huge")]
            Self::HuCalendar01 => &huge::HU_CALENDAR_0_1,
            #[cfg(feature = "huge")]
            Self::HuCalendarAdd01 => &huge::HU_CALENDAR_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuCalendarCheck01 => &huge::HU_CALENDAR_CHECK_0_1,
            #[cfg(feature = "huge")]
            Self::HuCalendarMinus01 => &huge::HU_CALENDAR_MINUS_0_1,
            #[cfg(feature = "huge")]
            Self::HuCalendarOff => &huge::HU_CALENDAR_OFF,
            #[cfg(feature = "huge")]
            Self::HuCalendarRemove01 => &huge::HU_CALENDAR_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuCamera01 => &huge::HU_CAMERA_0_1,
            #[cfg(feature = "huge")]
            Self::HuCameraOff01 => &huge::HU_CAMERA_OFF_0_1,
            #[cfg(feature = "huge")]
            Self::HuCancel01 => &huge::HU_CANCEL_0_1,
            #[cfg(feature = "huge")]
            Self::HuCancelCircle => &huge::HU_CANCEL_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuCancelSquare => &huge::HU_CANCEL_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuChartLine => &huge::HU_CHART_LINE,
            #[cfg(feature = "huge")]
            Self::HuChat01 => &huge::HU_CHAT_0_1,
            #[cfg(feature = "huge")]
            Self::HuChatGpt => &huge::HU_CHAT_GPT,
            #[cfg(feature = "huge")]
            Self::HuCheck => &huge::HU_CHECK,
            #[cfg(feature = "huge")]
            Self::HuCheckCheck => &huge::HU_CHECK_CHECK,
            #[cfg(feature = "huge")]
            Self::HuCheckList => &huge::HU_CHECK_LIST,
            #[cfg(feature = "huge")]
            Self::HuCheckmarkCircle01 => &huge::HU_CHECKMARK_CIRCLE_0_1,
            #[cfg(feature = "huge")]
            Self::HuCheckmarkSquare01 => &huge::HU_CHECKMARK_SQUARE_0_1,
            #[cfg(feature = "huge")]
            Self::HuChevronDown => &huge::HU_CHEVRON_DOWN,
            #[cfg(feature = "huge")]
            Self::HuChevronLeft => &huge::HU_CHEVRON_LEFT,
            #[cfg(feature = "huge")]
            Self::HuChevronRight => &huge::HU_CHEVRON_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuChevronUp => &huge::HU_CHEVRON_UP,
            #[cfg(feature = "huge")]
            Self::HuClaude => &huge::HU_CLAUDE,
            #[cfg(feature = "huge")]
            Self::HuClock01 => &huge::HU_CLOCK_0_1,
            #[cfg(feature = "huge")]
            Self::HuCode => &huge::HU_CODE,
            #[cfg(feature = "huge")]
            Self::HuCodeXml => &huge::HU_CODE_XML,
            #[cfg(feature = "huge")]
            Self::HuCoffee01 => &huge::HU_COFFEE_0_1,
            #[cfg(feature = "huge")]
            Self::HuCoffee02 => &huge::HU_COFFEE_0_2,
            #[cfg(feature = "huge")]
            Self::HuCoffee03 => &huge::HU_COFFEE_0_3,
            #[cfg(feature = "huge")]
            Self::HuCoffeeBeans => &huge::HU_COFFEE_BEANS,
            #[cfg(feature = "huge")]
            Self::HuCollapse => &huge::HU_COLLAPSE,
            #[cfg(feature = "huge")]
            Self::HuCommand => &huge::HU_COMMAND,
            #[cfg(feature = "huge")]
            Self::HuCommandLine => &huge::HU_COMMAND_LINE,
            #[cfg(feature = "huge")]
            Self::HuCompass01 => &huge::HU_COMPASS_0_1,
            #[cfg(feature = "huge")]
            Self::HuCompass02 => &huge::HU_COMPASS_0_2,
            #[cfg(feature = "huge")]
            Self::HuComponent => &huge::HU_COMPONENT,
            #[cfg(feature = "huge")]
            Self::HuConfused => &huge::HU_CONFUSED,
            #[cfg(feature = "huge")]
            Self::HuCookie => &huge::HU_COOKIE,
            #[cfg(feature = "huge")]
            Self::HuCopilot => &huge::HU_COPILOT,
            #[cfg(feature = "huge")]
            Self::HuCopy => &huge::HU_COPY,
            #[cfg(feature = "huge")]
            Self::HuCopyCheck => &huge::HU_COPY_CHECK,
            #[cfg(feature = "huge")]
            Self::HuCornerDownLeft => &huge::HU_CORNER_DOWN_LEFT,
            #[cfg(feature = "huge")]
            Self::HuCornerDownRight => &huge::HU_CORNER_DOWN_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuCornerLeftDown => &huge::HU_CORNER_LEFT_DOWN,
            #[cfg(feature = "huge")]
            Self::HuCornerLeftUp => &huge::HU_CORNER_LEFT_UP,
            #[cfg(feature = "huge")]
            Self::HuCornerRightDown => &huge::HU_CORNER_RIGHT_DOWN,
            #[cfg(feature = "huge")]
            Self::HuCornerRightUp => &huge::HU_CORNER_RIGHT_UP,
            #[cfg(feature = "huge")]
            Self::HuCornerUpLeft => &huge::HU_CORNER_UP_LEFT,
            #[cfg(feature = "huge")]
            Self::HuCornerUpRight => &huge::HU_CORNER_UP_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuCoupon01 => &huge::HU_COUPON_0_1,
            #[cfg(feature = "huge")]
            Self::HuCpu => &huge::HU_CPU,
            #[cfg(feature = "huge")]
            Self::HuCreditCard => &huge::HU_CREDIT_CARD,
            #[cfg(feature = "huge")]
            Self::HuCursor01 => &huge::HU_CURSOR_0_1,
            #[cfg(feature = "huge")]
            Self::HuCursorPointer01 => &huge::HU_CURSOR_POINTER_0_1,
            #[cfg(feature = "huge")]
            Self::HuDashboard01 => &huge::HU_DASHBOARD_0_1,
            #[cfg(feature = "huge")]
            Self::HuDashboard02 => &huge::HU_DASHBOARD_0_2,
            #[cfg(feature = "huge")]
            Self::HuDashboard03 => &huge::HU_DASHBOARD_0_3,
            #[cfg(feature = "huge")]
            Self::HuDatabase01 => &huge::HU_DATABASE_0_1,
            #[cfg(feature = "huge")]
            Self::HuDeepseek => &huge::HU_DEEPSEEK,
            #[cfg(feature = "huge")]
            Self::HuDelete02 => &huge::HU_DELETE_0_2,
            #[cfg(feature = "huge")]
            Self::HuDeliveryBox01 => &huge::HU_DELIVERY_BOX_0_1,
            #[cfg(feature = "huge")]
            Self::HuDeliveryTracking01 => &huge::HU_DELIVERY_TRACKING_0_1,
            #[cfg(feature = "huge")]
            Self::HuDeliveryTruck01 => &huge::HU_DELIVERY_TRUCK_0_1,
            #[cfg(feature = "huge")]
            Self::HuDiscord => &huge::HU_DISCORD,
            #[cfg(feature = "huge")]
            Self::HuDiscountTag01 => &huge::HU_DISCOUNT_TAG_0_1,
            #[cfg(feature = "huge")]
            Self::HuDownload => &huge::HU_DOWNLOAD,
            #[cfg(feature = "huge")]
            Self::HuDribbble => &huge::HU_DRIBBBLE,
            #[cfg(feature = "huge")]
            Self::HuEdit02 => &huge::HU_EDIT_0_2,
            #[cfg(feature = "huge")]
            Self::HuExpand => &huge::HU_EXPAND,
            #[cfg(feature = "huge")]
            Self::HuEye => &huge::HU_EYE,
            #[cfg(feature = "huge")]
            Self::HuEyeOff => &huge::HU_EYE_OFF,
            #[cfg(feature = "huge")]
            Self::HuFacebook => &huge::HU_FACEBOOK,
            #[cfg(feature = "huge")]
            Self::HuFacebook01 => &huge::HU_FACEBOOK_0_1,
            #[cfg(feature = "huge")]
            Self::HuFigma => &huge::HU_FIGMA,
            #[cfg(feature = "huge")]
            Self::HuFile01 => &huge::HU_FILE_0_1,
            #[cfg(feature = "huge")]
            Self::HuFileAdd => &huge::HU_FILE_ADD,
            #[cfg(feature = "huge")]
            Self::HuFileBlock => &huge::HU_FILE_BLOCK,
            #[cfg(feature = "huge")]
            Self::HuFileCheck => &huge::HU_FILE_CHECK,
            #[cfg(feature = "huge")]
            Self::HuFileDown => &huge::HU_FILE_DOWN,
            #[cfg(feature = "huge")]
            Self::HuFileRemove => &huge::HU_FILE_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuFileUp => &huge::HU_FILE_UP,
            #[cfg(feature = "huge")]
            Self::HuFilm01 => &huge::HU_FILM_0_1,
            #[cfg(feature = "huge")]
            Self::HuFilter => &huge::HU_FILTER,
            #[cfg(feature = "huge")]
            Self::HuFilterAdd => &huge::HU_FILTER_ADD,
            #[cfg(feature = "huge")]
            Self::HuFilterRemove => &huge::HU_FILTER_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuFingerPrint => &huge::HU_FINGER_PRINT,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintAdd => &huge::HU_FINGER_PRINT_ADD,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintCheck => &huge::HU_FINGER_PRINT_CHECK,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintRemove => &huge::HU_FINGER_PRINT_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintScan => &huge::HU_FINGER_PRINT_SCAN,
            #[cfg(feature = "huge")]
            Self::HuFire => &huge::HU_FIRE,
            #[cfg(feature = "huge")]
            Self::HuFlag01 => &huge::HU_FLAG_0_1,
            #[cfg(feature = "huge")]
            Self::HuFlagOff => &huge::HU_FLAG_OFF,
            #[cfg(feature = "huge")]
            Self::HuFlash => &huge::HU_FLASH,
            #[cfg(feature = "huge")]
            Self::HuFlashOff => &huge::HU_FLASH_OFF,
            #[cfg(feature = "huge")]
            Self::HuFolder01 => &huge::HU_FOLDER_0_1,
            #[cfg(feature = "huge")]
            Self::HuFolderAdd => &huge::HU_FOLDER_ADD,
            #[cfg(feature = "huge")]
            Self::HuFolderCheck => &huge::HU_FOLDER_CHECK,
            #[cfg(feature = "huge")]
            Self::HuFolderMinus => &huge::HU_FOLDER_MINUS,
            #[cfg(feature = "huge")]
            Self::HuFolderOff => &huge::HU_FOLDER_OFF,
            #[cfg(feature = "huge")]
            Self::HuFolderRemove => &huge::HU_FOLDER_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuForward01 => &huge::HU_FORWARD_0_1,
            #[cfg(feature = "huge")]
            Self::HuFullScreen => &huge::HU_FULL_SCREEN,
            #[cfg(feature = "huge")]
            Self::HuGift => &huge::HU_GIFT,
            #[cfg(feature = "huge")]
            Self::HuGitBranch => &huge::HU_GIT_BRANCH,
            #[cfg(feature = "huge")]
            Self::HuGitCommit => &huge::HU_GIT_COMMIT,
            #[cfg(feature = "huge")]
            Self::HuGitFork => &huge::HU_GIT_FORK,
            #[cfg(feature = "huge")]
            Self::HuGitMerge => &huge::HU_GIT_MERGE,
            #[cfg(feature = "huge")]
            Self::HuGitPullRequest => &huge::HU_GIT_PULL_REQUEST,
            #[cfg(feature = "huge")]
            Self::HuGithub => &huge::HU_GITHUB,
            #[cfg(feature = "huge")]
            Self::HuGlobe02 => &huge::HU_GLOBE_0_2,
            #[cfg(feature = "huge")]
            Self::HuGoogle => &huge::HU_GOOGLE,
            #[cfg(feature = "huge")]
            Self::HuGoogleDoc => &huge::HU_GOOGLE_DOC,
            #[cfg(feature = "huge")]
            Self::HuGoogleDrive => &huge::HU_GOOGLE_DRIVE,
            #[cfg(feature = "huge")]
            Self::HuGoogleGemini => &huge::HU_GOOGLE_GEMINI,
            #[cfg(feature = "huge")]
            Self::HuGoogleHome => &huge::HU_GOOGLE_HOME,
            #[cfg(feature = "huge")]
            Self::HuGoogleLens => &huge::HU_GOOGLE_LENS,
            #[cfg(feature = "huge")]
            Self::HuGoogleMaps => &huge::HU_GOOGLE_MAPS,
            #[cfg(feature = "huge")]
            Self::HuGooglePhotos => &huge::HU_GOOGLE_PHOTOS,
            #[cfg(feature = "huge")]
            Self::HuGoogleSheet => &huge::HU_GOOGLE_SHEET,
            #[cfg(feature = "huge")]
            Self::HuGridView => &huge::HU_GRID_VIEW,
            #[cfg(feature = "huge")]
            Self::HuGrok => &huge::HU_GROK,
            #[cfg(feature = "huge")]
            Self::HuGrok02 => &huge::HU_GROK_0_2,
            #[cfg(feature = "huge")]
            Self::HuHandshake => &huge::HU_HANDSHAKE,
            #[cfg(feature = "huge")]
            Self::HuHeadphoneOff => &huge::HU_HEADPHONE_OFF,
            #[cfg(feature = "huge")]
            Self::HuHeadphones => &huge::HU_HEADPHONES,
            #[cfg(feature = "huge")]
            Self::HuHeart => &huge::HU_HEART,
            #[cfg(feature = "huge")]
            Self::HuHeartAdd => &huge::HU_HEART_ADD,
            #[cfg(feature = "huge")]
            Self::HuHeartCheck => &huge::HU_HEART_CHECK,
            #[cfg(feature = "huge")]
            Self::HuHeartMinus => &huge::HU_HEART_MINUS,
            #[cfg(feature = "huge")]
            Self::HuHeartOff => &huge::HU_HEART_OFF,
            #[cfg(feature = "huge")]
            Self::HuHeartRemove => &huge::HU_HEART_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuHelpCircle => &huge::HU_HELP_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuHelpSquare => &huge::HU_HELP_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuHome01 => &huge::HU_HOME_0_1,
            #[cfg(feature = "huge")]
            Self::HuHome02 => &huge::HU_HOME_0_2,
            #[cfg(feature = "huge")]
            Self::HuHourglass => &huge::HU_HOURGLASS,
            #[cfg(feature = "huge")]
            Self::HuHourglassOff => &huge::HU_HOURGLASS_OFF,
            #[cfg(feature = "huge")]
            Self::HuId => &huge::HU_ID,
            #[cfg(feature = "huge")]
            Self::HuIdVerified => &huge::HU_ID_VERIFIED,
            #[cfg(feature = "huge")]
            Self::HuIdea01 => &huge::HU_IDEA_0_1,
            #[cfg(feature = "huge")]
            Self::HuImage01 => &huge::HU_IMAGE_0_1,
            #[cfg(feature = "huge")]
            Self::HuImageAdd01 => &huge::HU_IMAGE_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuImageOff => &huge::HU_IMAGE_OFF,
            #[cfg(feature = "huge")]
            Self::HuImageRemove01 => &huge::HU_IMAGE_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuInformationCircle => &huge::HU_INFORMATION_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuInformationDiamond => &huge::HU_INFORMATION_DIAMOND,
            #[cfg(feature = "huge")]
            Self::HuInformationSquare => &huge::HU_INFORMATION_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuInstagram => &huge::HU_INSTAGRAM,
            #[cfg(feature = "huge")]
            Self::HuInvoice01 => &huge::HU_INVOICE_0_1,
            #[cfg(feature = "huge")]
            Self::HuKanban => &huge::HU_KANBAN,
            #[cfg(feature = "huge")]
            Self::HuKey01 => &huge::HU_KEY_0_1,
            #[cfg(feature = "huge")]
            Self::HuKey02 => &huge::HU_KEY_0_2,
            #[cfg(feature = "huge")]
            Self::HuKeyboard => &huge::HU_KEYBOARD,
            #[cfg(feature = "huge")]
            Self::HuKeyboardOff => &huge::HU_KEYBOARD_OFF,
            #[cfg(feature = "huge")]
            Self::HuKimiAi => &huge::HU_KIMI_AI,
            #[cfg(feature = "huge")]
            Self::HuLaugh => &huge::HU_LAUGH,
            #[cfg(feature = "huge")]
            Self::HuLayers01 => &huge::HU_LAYERS_0_1,
            #[cfg(feature = "huge")]
            Self::HuLayout01 => &huge::HU_LAYOUT_0_1,
            #[cfg(feature = "huge")]
            Self::HuLayout02 => &huge::HU_LAYOUT_0_2,
            #[cfg(feature = "huge")]
            Self::HuLayout03 => &huge::HU_LAYOUT_0_3,
            #[cfg(feature = "huge")]
            Self::HuLayout04 => &huge::HU_LAYOUT_0_4,
            #[cfg(feature = "huge")]
            Self::HuLayout05 => &huge::HU_LAYOUT_0_5,
            #[cfg(feature = "huge")]
            Self::HuLayout06 => &huge::HU_LAYOUT_0_6,
            #[cfg(feature = "huge")]
            Self::HuLayout07 => &huge::HU_LAYOUT_0_7,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignBottom => &huge::HU_LAYOUT_ALIGN_BOTTOM,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignLeft => &huge::HU_LAYOUT_ALIGN_LEFT,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignRight => &huge::HU_LAYOUT_ALIGN_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignTop => &huge::HU_LAYOUT_ALIGN_TOP,
            #[cfg(feature = "huge")]
            Self::HuLayoutDashboard => &huge::HU_LAYOUT_DASHBOARD,
            #[cfg(feature = "huge")]
            Self::HuLayoutGrid => &huge::HU_LAYOUT_GRID,
            #[cfg(feature = "huge")]
            Self::HuLayoutList => &huge::HU_LAYOUT_LIST,
            #[cfg(feature = "huge")]
            Self::HuLayoutPanelLeft => &huge::HU_LAYOUT_PANEL_LEFT,
            #[cfg(feature = "huge")]
            Self::HuLayoutPanelTop => &huge::HU_LAYOUT_PANEL_TOP,
            #[cfg(feature = "huge")]
            Self::HuLayoutTemplate => &huge::HU_LAYOUT_TEMPLATE,
            #[cfg(feature = "huge")]
            Self::HuLayoutThreeColumn => &huge::HU_LAYOUT_THREE_COLUMN,
            #[cfg(feature = "huge")]
            Self::HuLayoutThreeRow => &huge::HU_LAYOUT_THREE_ROW,
            #[cfg(feature = "huge")]
            Self::HuLayoutTwoColumn => &huge::HU_LAYOUT_TWO_COLUMN,
            #[cfg(feature = "huge")]
            Self::HuLayoutTwoRow => &huge::HU_LAYOUT_TWO_ROW,
            #[cfg(feature = "huge")]
            Self::HuLeftToRightListBullet => &huge::HU_LEFT_TO_RIGHT_LIST_BULLET,
            #[cfg(feature = "huge")]
            Self::HuLeftToRightListNumber => &huge::HU_LEFT_TO_RIGHT_LIST_NUMBER,
            #[cfg(feature = "huge")]
            Self::HuLightbulb => &huge::HU_LIGHTBULB,
            #[cfg(feature = "huge")]
            Self::HuLightbulbOff => &huge::HU_LIGHTBULB_OFF,
            #[cfg(feature = "huge")]
            Self::HuLink01 => &huge::HU_LINK_0_1,
            #[cfg(feature = "huge")]
            Self::HuLinkOff => &huge::HU_LINK_OFF,
            #[cfg(feature = "huge")]
            Self::HuLinkedin01 => &huge::HU_LINKEDIN_0_1,
            #[cfg(feature = "huge")]
            Self::HuListView => &huge::HU_LIST_VIEW,
            #[cfg(feature = "huge")]
            Self::HuLoading01 => &huge::HU_LOADING_0_1,
            #[cfg(feature = "huge")]
            Self::HuLoading02 => &huge::HU_LOADING_0_2,
            #[cfg(feature = "huge")]
            Self::HuLocation01 => &huge::HU_LOCATION_0_1,
            #[cfg(feature = "huge")]
            Self::HuLocationAdd01 => &huge::HU_LOCATION_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuLocationCheck01 => &huge::HU_LOCATION_CHECK_0_1,
            #[cfg(feature = "huge")]
            Self::HuLocationRemove01 => &huge::HU_LOCATION_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuLockKeyhole => &huge::HU_LOCK_KEYHOLE,
            #[cfg(feature = "huge")]
            Self::HuLockKeyholeOpen => &huge::HU_LOCK_KEYHOLE_OPEN,
            #[cfg(feature = "huge")]
            Self::HuLockOpen => &huge::HU_LOCK_OPEN,
            #[cfg(feature = "huge")]
            Self::HuLockPassword => &huge::HU_LOCK_PASSWORD,
            #[cfg(feature = "huge")]
            Self::HuLogin01 => &huge::HU_LOGIN_0_1,
            #[cfg(feature = "huge")]
            Self::HuLogout01 => &huge::HU_LOGOUT_0_1,
            #[cfg(feature = "huge")]
            Self::HuMail01 => &huge::HU_MAIL_0_1,
            #[cfg(feature = "huge")]
            Self::HuMailAdd01 => &huge::HU_MAIL_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuMailCheck => &huge::HU_MAIL_CHECK,
            #[cfg(feature = "huge")]
            Self::HuMailMinus01 => &huge::HU_MAIL_MINUS_0_1,
            #[cfg(feature = "huge")]
            Self::HuMailOpen01 => &huge::HU_MAIL_OPEN_0_1,
            #[cfg(feature = "huge")]
            Self::HuMailRemove01 => &huge::HU_MAIL_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuMastodon => &huge::HU_MASTODON,
            #[cfg(feature = "huge")]
            Self::HuMaximizeScreen => &huge::HU_MAXIMIZE_SCREEN,
            #[cfg(feature = "huge")]
            Self::HuMediumSquare => &huge::HU_MEDIUM_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuMegaphone01 => &huge::HU_MEGAPHONE_0_1,
            #[cfg(feature = "huge")]
            Self::HuMegaphoneOff => &huge::HU_MEGAPHONE_OFF,
            #[cfg(feature = "huge")]
            Self::HuMenu01 => &huge::HU_MENU_0_1,
            #[cfg(feature = "huge")]
            Self::HuMenu02 => &huge::HU_MENU_0_2,
            #[cfg(feature = "huge")]
            Self::HuMessage01 => &huge::HU_MESSAGE_0_1,
            #[cfg(feature = "huge")]
            Self::HuMic01 => &huge::HU_MIC_0_1,
            #[cfg(feature = "huge")]
            Self::HuMicOff01 => &huge::HU_MIC_OFF_0_1,
            #[cfg(feature = "huge")]
            Self::HuMicrosoft => &huge::HU_MICROSOFT,
            #[cfg(feature = "huge")]
            Self::HuMicrosoftAdmin => &huge::HU_MICROSOFT_ADMIN,
            #[cfg(feature = "huge")]
            Self::HuMinimizeScreen => &huge::HU_MINIMIZE_SCREEN,
            #[cfg(feature = "huge")]
            Self::HuMinusSign => &huge::HU_MINUS_SIGN,
            #[cfg(feature = "huge")]
            Self::HuMinusSignCircle => &huge::HU_MINUS_SIGN_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuMinusSignSquare => &huge::HU_MINUS_SIGN_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuMistral => &huge::HU_MISTRAL,
            #[cfg(feature = "huge")]
            Self::HuMoneyBag01 => &huge::HU_MONEY_BAG_0_1,
            #[cfg(feature = "huge")]
            Self::HuMoon01 => &huge::HU_MOON_0_1,
            #[cfg(feature = "huge")]
            Self::HuMoreHorizontal => &huge::HU_MORE_HORIZONTAL,
            #[cfg(feature = "huge")]
            Self::HuMoreVertical => &huge::HU_MORE_VERTICAL,
            #[cfg(feature = "huge")]
            Self::HuMousePointerClick01 => &huge::HU_MOUSE_POINTER_CLICK_0_1,
            #[cfg(feature = "huge")]
            Self::HuMusic01 => &huge::HU_MUSIC_0_1,
            #[cfg(feature = "huge")]
            Self::HuMusicNote01 => &huge::HU_MUSIC_NOTE_0_1,
            #[cfg(feature = "huge")]
            Self::HuNeutral => &huge::HU_NEUTRAL,
            #[cfg(feature = "huge")]
            Self::HuNewTwitter => &huge::HU_NEW_TWITTER,
            #[cfg(feature = "huge")]
            Self::HuNewTwitterRectangle => &huge::HU_NEW_TWITTER_RECTANGLE,
            #[cfg(feature = "huge")]
            Self::HuNewspaper => &huge::HU_NEWSPAPER,
            #[cfg(feature = "huge")]
            Self::HuNotebook01 => &huge::HU_NOTEBOOK_0_1,
            #[cfg(feature = "huge")]
            Self::HuNotification => &huge::HU_NOTIFICATION,
            #[cfg(feature = "huge")]
            Self::HuNotification02 => &huge::HU_NOTIFICATION_0_2,
            #[cfg(feature = "huge")]
            Self::HuNotificationOff => &huge::HU_NOTIFICATION_OFF,
            #[cfg(feature = "huge")]
            Self::HuNotificationOff02 => &huge::HU_NOTIFICATION_OFF_0_2,
            #[cfg(feature = "huge")]
            Self::HuOffice365 => &huge::HU_OFFICE_3_6_5,
            #[cfg(feature = "huge")]
            Self::HuPackageDelivered => &huge::HU_PACKAGE_DELIVERED,
            #[cfg(feature = "huge")]
            Self::HuPaintBrush01 => &huge::HU_PAINT_BRUSH_0_1,
            #[cfg(feature = "huge")]
            Self::HuPalette => &huge::HU_PALETTE,
            #[cfg(feature = "huge")]
            Self::HuPanelBottom => &huge::HU_PANEL_BOTTOM,
            #[cfg(feature = "huge")]
            Self::HuPanelBottomClose => &huge::HU_PANEL_BOTTOM_CLOSE,
            #[cfg(feature = "huge")]
            Self::HuPanelBottomOpen => &huge::HU_PANEL_BOTTOM_OPEN,
            #[cfg(feature = "huge")]
            Self::HuPanelLeft => &huge::HU_PANEL_LEFT,
            #[cfg(feature = "huge")]
            Self::HuPanelLeftClose => &huge::HU_PANEL_LEFT_CLOSE,
            #[cfg(feature = "huge")]
            Self::HuPanelLeftOpen => &huge::HU_PANEL_LEFT_OPEN,
            #[cfg(feature = "huge")]
            Self::HuPanelRight => &huge::HU_PANEL_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuPanelRightClose => &huge::HU_PANEL_RIGHT_CLOSE,
            #[cfg(feature = "huge")]
            Self::HuPanelRightOpen => &huge::HU_PANEL_RIGHT_OPEN,
            #[cfg(feature = "huge")]
            Self::HuPanelTop => &huge::HU_PANEL_TOP,
            #[cfg(feature = "huge")]
            Self::HuPanelTopClose => &huge::HU_PANEL_TOP_CLOSE,
            #[cfg(feature = "huge")]
            Self::HuPanelTopOpen => &huge::HU_PANEL_TOP_OPEN,
            #[cfg(feature = "huge")]
            Self::HuPassport => &huge::HU_PASSPORT,
            #[cfg(feature = "huge")]
            Self::HuPassportExpired => &huge::HU_PASSPORT_EXPIRED,
            #[cfg(feature = "huge")]
            Self::HuPassportValid => &huge::HU_PASSPORT_VALID,
            #[cfg(feature = "huge")]
            Self::HuPasswordValidation => &huge::HU_PASSWORD_VALIDATION,
            #[cfg(feature = "huge")]
            Self::HuPause => &huge::HU_PAUSE,
            #[cfg(feature = "huge")]
            Self::HuPaymentSuccess01 => &huge::HU_PAYMENT_SUCCESS_0_1,
            #[cfg(feature = "huge")]
            Self::HuPen01 => &huge::HU_PEN_0_1,
            #[cfg(feature = "huge")]
            Self::HuPencil => &huge::HU_PENCIL,
            #[cfg(feature = "huge")]
            Self::HuPencilOff => &huge::HU_PENCIL_OFF,
            #[cfg(feature = "huge")]
            Self::HuPercent => &huge::HU_PERCENT,
            #[cfg(feature = "huge")]
            Self::HuPerplexityAi => &huge::HU_PERPLEXITY_AI,
            #[cfg(feature = "huge")]
            Self::HuPhone => &huge::HU_PHONE,
            #[cfg(feature = "huge")]
            Self::HuPhoneIncoming => &huge::HU_PHONE_INCOMING,
            #[cfg(feature = "huge")]
            Self::HuPhoneMissed => &huge::HU_PHONE_MISSED,
            #[cfg(feature = "huge")]
            Self::HuPhoneOff => &huge::HU_PHONE_OFF,
            #[cfg(feature = "huge")]
            Self::HuPhoneOutgoing => &huge::HU_PHONE_OUTGOING,
            #[cfg(feature = "huge")]
            Self::HuPinterest => &huge::HU_PINTEREST,
            #[cfg(feature = "huge")]
            Self::HuPlay => &huge::HU_PLAY,
            #[cfg(feature = "huge")]
            Self::HuPlaylist01 => &huge::HU_PLAYLIST_0_1,
            #[cfg(feature = "huge")]
            Self::HuPodcast => &huge::HU_PODCAST,
            #[cfg(feature = "huge")]
            Self::HuPrinter => &huge::HU_PRINTER,
            #[cfg(feature = "huge")]
            Self::HuPrinterOff => &huge::HU_PRINTER_OFF,
            #[cfg(feature = "huge")]
            Self::HuQrCode01 => &huge::HU_QR_CODE_0_1,
            #[cfg(feature = "huge")]
            Self::HuQrCodeScan => &huge::HU_QR_CODE_SCAN,
            #[cfg(feature = "huge")]
            Self::HuQuote => &huge::HU_QUOTE,
            #[cfg(feature = "huge")]
            Self::HuQwen => &huge::HU_QWEN,
            #[cfg(feature = "huge")]
            Self::HuReceipt => &huge::HU_RECEIPT,
            #[cfg(feature = "huge")]
            Self::HuReddit => &huge::HU_REDDIT,
            #[cfg(feature = "huge")]
            Self::HuRedo => &huge::HU_REDO,
            #[cfg(feature = "huge")]
            Self::HuRefresh01 => &huge::HU_REFRESH_0_1,
            #[cfg(feature = "huge")]
            Self::HuRepeat => &huge::HU_REPEAT,
            #[cfg(feature = "huge")]
            Self::HuRepeatOff => &huge::HU_REPEAT_OFF,
            #[cfg(feature = "huge")]
            Self::HuRepeatOne01 => &huge::HU_REPEAT_ONE_0_1,
            #[cfg(feature = "huge")]
            Self::HuRepository => &huge::HU_REPOSITORY,
            #[cfg(feature = "huge")]
            Self::HuReturnRequest => &huge::HU_RETURN_REQUEST,
            #[cfg(feature = "huge")]
            Self::HuRocket01 => &huge::HU_ROCKET_0_1,
            #[cfg(feature = "huge")]
            Self::HuSad01 => &huge::HU_SAD_0_1,
            #[cfg(feature = "huge")]
            Self::HuSave => &huge::HU_SAVE,
            #[cfg(feature = "huge")]
            Self::HuSaveOff => &huge::HU_SAVE_OFF,
            #[cfg(feature = "huge")]
            Self::HuScan => &huge::HU_SCAN,
            #[cfg(feature = "huge")]
            Self::HuScissor01 => &huge::HU_SCISSOR_0_1,
            #[cfg(feature = "huge")]
            Self::HuScroll01 => &huge::HU_SCROLL_0_1,
            #[cfg(feature = "huge")]
            Self::HuSearch => &huge::HU_SEARCH,
            #[cfg(feature = "huge")]
            Self::HuSecurityBlock => &huge::HU_SECURITY_BLOCK,
            #[cfg(feature = "huge")]
            Self::HuSecurityCheck => &huge::HU_SECURITY_CHECK,
            #[cfg(feature = "huge")]
            Self::HuSecurityLock => &huge::HU_SECURITY_LOCK,
            #[cfg(feature = "huge")]
            Self::HuSecurityWarning => &huge::HU_SECURITY_WARNING,
            #[cfg(feature = "huge")]
            Self::HuSend => &huge::HU_SEND,
            #[cfg(feature = "huge")]
            Self::HuServer => &huge::HU_SERVER,
            #[cfg(feature = "huge")]
            Self::HuServerOff => &huge::HU_SERVER_OFF,
            #[cfg(feature = "huge")]
            Self::HuSettings01 => &huge::HU_SETTINGS_0_1,
            #[cfg(feature = "huge")]
            Self::HuSettings02 => &huge::HU_SETTINGS_0_2,
            #[cfg(feature = "huge")]
            Self::HuShare01 => &huge::HU_SHARE_0_1,
            #[cfg(feature = "huge")]
            Self::HuShield01 => &huge::HU_SHIELD_0_1,
            #[cfg(feature = "huge")]
            Self::HuShield02 => &huge::HU_SHIELD_0_2,
            #[cfg(feature = "huge")]
            Self::HuShieldAlert => &huge::HU_SHIELD_ALERT,
            #[cfg(feature = "huge")]
            Self::HuShieldCheck => &huge::HU_SHIELD_CHECK,
            #[cfg(feature = "huge")]
            Self::HuShieldMinus => &huge::HU_SHIELD_MINUS,
            #[cfg(feature = "huge")]
            Self::HuShieldOff => &huge::HU_SHIELD_OFF,
            #[cfg(feature = "huge")]
            Self::HuShieldPlus => &huge::HU_SHIELD_PLUS,
            #[cfg(feature = "huge")]
            Self::HuShieldX => &huge::HU_SHIELD_X,
            #[cfg(feature = "huge")]
            Self::HuShoppingBag01 => &huge::HU_SHOPPING_BAG_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagAdd => &huge::HU_SHOPPING_BAG_ADD,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagCheck => &huge::HU_SHOPPING_BAG_CHECK,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagRemove => &huge::HU_SHOPPING_BAG_REMOVE,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasket01 => &huge::HU_SHOPPING_BASKET_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasketAdd01 => &huge::HU_SHOPPING_BASKET_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasketRemove01 => &huge::HU_SHOPPING_BASKET_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingCart01 => &huge::HU_SHOPPING_CART_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartAdd01 => &huge::HU_SHOPPING_CART_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartCheck01 => &huge::HU_SHOPPING_CART_CHECK_0_1,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartRemove01 => &huge::HU_SHOPPING_CART_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuShuffle => &huge::HU_SHUFFLE,
            #[cfg(feature = "huge")]
            Self::HuSidebarBottom => &huge::HU_SIDEBAR_BOTTOM,
            #[cfg(feature = "huge")]
            Self::HuSidebarLeft => &huge::HU_SIDEBAR_LEFT,
            #[cfg(feature = "huge")]
            Self::HuSidebarRight => &huge::HU_SIDEBAR_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuSidebarTop => &huge::HU_SIDEBAR_TOP,
            #[cfg(feature = "huge")]
            Self::HuSiri => &huge::HU_SIRI,
            #[cfg(feature = "huge")]
            Self::HuSiriNew => &huge::HU_SIRI_NEW,
            #[cfg(feature = "huge")]
            Self::HuSkype => &huge::HU_SKYPE,
            #[cfg(feature = "huge")]
            Self::HuSlack => &huge::HU_SLACK,
            #[cfg(feature = "huge")]
            Self::HuSlidersHorizontal => &huge::HU_SLIDERS_HORIZONTAL,
            #[cfg(feature = "huge")]
            Self::HuSlidersVertical => &huge::HU_SLIDERS_VERTICAL,
            #[cfg(feature = "huge")]
            Self::HuSmile => &huge::HU_SMILE,
            #[cfg(feature = "huge")]
            Self::HuSnapchat => &huge::HU_SNAPCHAT,
            #[cfg(feature = "huge")]
            Self::HuSorting01 => &huge::HU_SORTING_0_1,
            #[cfg(feature = "huge")]
            Self::HuSortingDown => &huge::HU_SORTING_DOWN,
            #[cfg(feature = "huge")]
            Self::HuSortingUp => &huge::HU_SORTING_UP,
            #[cfg(feature = "huge")]
            Self::HuSparkle => &huge::HU_SPARKLE,
            #[cfg(feature = "huge")]
            Self::HuSparkles => &huge::HU_SPARKLES,
            #[cfg(feature = "huge")]
            Self::HuSpeaker01 => &huge::HU_SPEAKER_0_1,
            #[cfg(feature = "huge")]
            Self::HuSpotify => &huge::HU_SPOTIFY,
            #[cfg(feature = "huge")]
            Self::HuStar => &huge::HU_STAR,
            #[cfg(feature = "huge")]
            Self::HuStarOff => &huge::HU_STAR_OFF,
            #[cfg(feature = "huge")]
            Self::HuStop => &huge::HU_STOP,
            #[cfg(feature = "huge")]
            Self::HuStore01 => &huge::HU_STORE_0_1,
            #[cfg(feature = "huge")]
            Self::HuStoreAdd01 => &huge::HU_STORE_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuStoreRemove01 => &huge::HU_STORE_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuSun01 => &huge::HU_SUN_0_1,
            #[cfg(feature = "huge")]
            Self::HuTable => &huge::HU_TABLE,
            #[cfg(feature = "huge")]
            Self::HuTag01 => &huge::HU_TAG_0_1,
            #[cfg(feature = "huge")]
            Self::HuTarget01 => &huge::HU_TARGET_0_1,
            #[cfg(feature = "huge")]
            Self::HuTask01 => &huge::HU_TASK_0_1,
            #[cfg(feature = "huge")]
            Self::HuTaskAdd01 => &huge::HU_TASK_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuTaskRemove01 => &huge::HU_TASK_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuTelegram => &huge::HU_TELEGRAM,
            #[cfg(feature = "huge")]
            Self::HuTerminal => &huge::HU_TERMINAL,
            #[cfg(feature = "huge")]
            Self::HuText => &huge::HU_TEXT,
            #[cfg(feature = "huge")]
            Self::HuTextAlignCenter => &huge::HU_TEXT_ALIGN_CENTER,
            #[cfg(feature = "huge")]
            Self::HuTextAlignJustify => &huge::HU_TEXT_ALIGN_JUSTIFY,
            #[cfg(feature = "huge")]
            Self::HuTextAlignLeft => &huge::HU_TEXT_ALIGN_LEFT,
            #[cfg(feature = "huge")]
            Self::HuTextAlignRight => &huge::HU_TEXT_ALIGN_RIGHT,
            #[cfg(feature = "huge")]
            Self::HuTextBold => &huge::HU_TEXT_BOLD,
            #[cfg(feature = "huge")]
            Self::HuTextFont => &huge::HU_TEXT_FONT,
            #[cfg(feature = "huge")]
            Self::HuTextIndentLess => &huge::HU_TEXT_INDENT_LESS,
            #[cfg(feature = "huge")]
            Self::HuTextIndentMore => &huge::HU_TEXT_INDENT_MORE,
            #[cfg(feature = "huge")]
            Self::HuTextItalic => &huge::HU_TEXT_ITALIC,
            #[cfg(feature = "huge")]
            Self::HuTextStrikethrough => &huge::HU_TEXT_STRIKETHROUGH,
            #[cfg(feature = "huge")]
            Self::HuTextUnderline => &huge::HU_TEXT_UNDERLINE,
            #[cfg(feature = "huge")]
            Self::HuThreads => &huge::HU_THREADS,
            #[cfg(feature = "huge")]
            Self::HuThreadsRectangle => &huge::HU_THREADS_RECTANGLE,
            #[cfg(feature = "huge")]
            Self::HuThumbsDown => &huge::HU_THUMBS_DOWN,
            #[cfg(feature = "huge")]
            Self::HuThumbsUp => &huge::HU_THUMBS_UP,
            #[cfg(feature = "huge")]
            Self::HuTiktok => &huge::HU_TIKTOK,
            #[cfg(feature = "huge")]
            Self::HuTimer01 => &huge::HU_TIMER_0_1,
            #[cfg(feature = "huge")]
            Self::HuTimerOff => &huge::HU_TIMER_OFF,
            #[cfg(feature = "huge")]
            Self::HuTimerReset => &huge::HU_TIMER_RESET,
            #[cfg(feature = "huge")]
            Self::HuToggleOff => &huge::HU_TOGGLE_OFF,
            #[cfg(feature = "huge")]
            Self::HuToggleOn => &huge::HU_TOGGLE_ON,
            #[cfg(feature = "huge")]
            Self::HuTrophy => &huge::HU_TROPHY,
            #[cfg(feature = "huge")]
            Self::HuTwitch => &huge::HU_TWITCH,
            #[cfg(feature = "huge")]
            Self::HuTwitter => &huge::HU_TWITTER,
            #[cfg(feature = "huge")]
            Self::HuTwitterSquare => &huge::HU_TWITTER_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuUndo => &huge::HU_UNDO,
            #[cfg(feature = "huge")]
            Self::HuUpload01 => &huge::HU_UPLOAD_0_1,
            #[cfg(feature = "huge")]
            Self::HuUser => &huge::HU_USER,
            #[cfg(feature = "huge")]
            Self::HuUserAdd01 => &huge::HU_USER_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuUserBlock01 => &huge::HU_USER_BLOCK_0_1,
            #[cfg(feature = "huge")]
            Self::HuUserCheck01 => &huge::HU_USER_CHECK_0_1,
            #[cfg(feature = "huge")]
            Self::HuUserCircle => &huge::HU_USER_CIRCLE,
            #[cfg(feature = "huge")]
            Self::HuUserGroup => &huge::HU_USER_GROUP,
            #[cfg(feature = "huge")]
            Self::HuUserMinus01 => &huge::HU_USER_MINUS_0_1,
            #[cfg(feature = "huge")]
            Self::HuUserRemove01 => &huge::HU_USER_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuUserSettings01 => &huge::HU_USER_SETTINGS_0_1,
            #[cfg(feature = "huge")]
            Self::HuVideo01 => &huge::HU_VIDEO_0_1,
            #[cfg(feature = "huge")]
            Self::HuVideo02 => &huge::HU_VIDEO_0_2,
            #[cfg(feature = "huge")]
            Self::HuVideoOff => &huge::HU_VIDEO_OFF,
            #[cfg(feature = "huge")]
            Self::HuVkSquare => &huge::HU_VK_SQUARE,
            #[cfg(feature = "huge")]
            Self::HuVolume01 => &huge::HU_VOLUME_0_1,
            #[cfg(feature = "huge")]
            Self::HuVolumeHigh => &huge::HU_VOLUME_HIGH,
            #[cfg(feature = "huge")]
            Self::HuVolumeMinus => &huge::HU_VOLUME_MINUS,
            #[cfg(feature = "huge")]
            Self::HuVolumeMute01 => &huge::HU_VOLUME_MUTE_0_1,
            #[cfg(feature = "huge")]
            Self::HuVolumeMute02 => &huge::HU_VOLUME_MUTE_0_2,
            #[cfg(feature = "huge")]
            Self::HuVolumeOff => &huge::HU_VOLUME_OFF,
            #[cfg(feature = "huge")]
            Self::HuVolumeUp => &huge::HU_VOLUME_UP,
            #[cfg(feature = "huge")]
            Self::HuWallet01 => &huge::HU_WALLET_0_1,
            #[cfg(feature = "huge")]
            Self::HuWalletAdd01 => &huge::HU_WALLET_ADD_0_1,
            #[cfg(feature = "huge")]
            Self::HuWalletRemove01 => &huge::HU_WALLET_REMOVE_0_1,
            #[cfg(feature = "huge")]
            Self::HuWaze => &huge::HU_WAZE,
            #[cfg(feature = "huge")]
            Self::HuWebhook => &huge::HU_WEBHOOK,
            #[cfg(feature = "huge")]
            Self::HuWebhookOff => &huge::HU_WEBHOOK_OFF,
            #[cfg(feature = "huge")]
            Self::HuWhatsapp => &huge::HU_WHATSAPP,
            #[cfg(feature = "huge")]
            Self::HuWifi01 => &huge::HU_WIFI_0_1,
            #[cfg(feature = "huge")]
            Self::HuWifiOff01 => &huge::HU_WIFI_OFF_0_1,
            #[cfg(feature = "huge")]
            Self::HuWindowsNew => &huge::HU_WINDOWS_NEW,
            #[cfg(feature = "huge")]
            Self::HuWindowsOld => &huge::HU_WINDOWS_OLD,
            #[cfg(feature = "huge")]
            Self::HuWorkflow => &huge::HU_WORKFLOW,
            #[cfg(feature = "huge")]
            Self::HuWpsOffice => &huge::HU_WPS_OFFICE,
            #[cfg(feature = "huge")]
            Self::HuWpsOfficeRectangle => &huge::HU_WPS_OFFICE_RECTANGLE,
            #[cfg(feature = "huge")]
            Self::HuYoutube => &huge::HU_YOUTUBE,
            #[cfg(feature = "huge")]
            Self::HuZoomIn => &huge::HU_ZOOM_IN,
            #[cfg(feature = "huge")]
            Self::HuZoomOut => &huge::HU_ZOOM_OUT,
        }
    }

    /// Returns the source library (`Lucide` or `Huge`).
    #[must_use]
    pub const fn library(self) -> Library {
        match self {
            #[cfg(feature = "lucide")]
            Self::LuAArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAccessibility => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuActivity => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlarmClockPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlignCenter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlignJustify => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlignLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAlignRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAnchor => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAngry => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAnnoyed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAppWindow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArchive => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigDownDash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigLeftDash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigRightDash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowBigUpDash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown01 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDown10 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownAZ => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownFromLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownNarrowWide => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownToDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownToLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownWideNarrow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowDownZA => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftFromLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowLeftToLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightFromLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowRightToLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp01 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUp10 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpAZ => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpFromDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpFromLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpNarrowWide => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpToLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpWideNarrow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuArrowUpZA => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAtSign => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAtom => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAudioLines => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAudioLinesOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAudioLinesX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuAudioWaveform => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBadgeCent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBadgeCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBadgeDollarSign => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBadgeInfo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBadgePercent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBaggageClaim => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBan => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBanknote => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBanknoteX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBarcode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBattery => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryCharging => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryFull => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryLow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryMedium => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBatteryWarning => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBell => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellElectric => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBellRing => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBicepsFlexed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBike => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBitcoin => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBlend => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBlocks => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBluetooth => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBold => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBolt => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookOpenCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookOpenText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmark => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBookmarkX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBox => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBoxes => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBrain => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBriefcase => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBringToFront => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBug => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBugOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBugPlay => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBuilding => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBuilding2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBuildingComplex => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuBuildingComplexPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalculator => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarChevronsRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarDays => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarFold => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarRange => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarSync => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendarX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCalendars => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCamera => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCameraOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCaptions => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCaseLower => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCaseSensitive => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCaseUpper => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCast => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCat => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCctv => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCctvOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartArea => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartBar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartBarBig => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartBarDecreasing => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartBarIncreasing => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartCandlestick => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartColumn => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnBig => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnDecreasing => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartColumnIncreasing => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartGantt => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartNetwork => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartNoAxesColumn => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartNoAxesCombined => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartPie => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartScatter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChartSpline => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCheckCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronFirst => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronLast => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsDownUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeftRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsLeftRightEllipsis => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsRightLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChevronsUpDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuChrome => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleAlert => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowOutUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleCheckBig => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleChevronUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleDollarSign => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleEllipsis => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleEuro => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePause => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePercent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePlay => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePoundSterling => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCirclePower => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleQuestionMark => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleSlash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleSlash2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleStar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleStop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleUser => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleUserRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCircleX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClapperboard => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClipboard => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClipboardCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClipboardClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClipboardList => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClipboardPaste => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockAlert => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockFading => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuClockPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloud => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudDownload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudDrizzle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudFog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudHail => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudLightning => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudMoon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudMoonRain => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudRain => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudRainWind => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudSnow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudSun => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudSunRain => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudSync => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudUpload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCloudy => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCodeXml => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCoffee => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCoins => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuColumns2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuColumns3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuColumns4 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCommand => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCompass => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuComponent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuContact => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuContactRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuContrast => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCookie => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCopy => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCopyCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCopyPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerLeftDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerLeftUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerRightDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerRightUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCornerUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCpu => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCard => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardReader => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCreditCardX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCrop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuCrown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabase => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseBackup => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabasePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDatabaseZap => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDelete => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiamond => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiamondMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiamondPercent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiamondPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDice5 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDisc => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDisc2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDisc3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDiscAlbum => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDollarSign => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDoorOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDownload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDroplet => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDroplets => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDrum => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuDumbbell => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEllipsis => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEllipsisVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEraser => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEuro => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuExpand => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuExternalLink => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEye => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEyeClosed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuEyeOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFacebook => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFactory => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFastForward => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFeather => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFigma => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFile => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileArchive => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileImage => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileKey => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileMusic => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFilePen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFilePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileScan => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileSpreadsheet => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileTerminal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileType => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFileX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFiles => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFilm => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFilter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFingerprintPattern => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFish => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFlag => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFlagOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFlagTriangleRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFlame => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFlaskConical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFoldVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolder => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderClosed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderKey => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderTree => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFolderX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFootprints => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFramer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFullscreen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuFunnelX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGalleryHorizontal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGamepad => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGauge => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGem => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGeorgianLari => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGhost => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGift => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitBranch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitBranchMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitBranchPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitCommitHorizontal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitCommitVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitCompare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitCompareArrows => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitFork => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitGraph => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitMerge => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitMergeConflict => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequest => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestArrow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestClosed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestCreate => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestCreateArrow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitPullRequestDraft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGithub => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGitlab => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGlobe => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGlobeLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGraduationCap => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2Check => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2Plus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid2x2X => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid3x2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGrid3x3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGripVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuGuitar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHammer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHand => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHandCoins => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHandHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHandshake => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHardDrive => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHardDriveDownload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHardDriveUpload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHaze => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading1 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading4 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading5 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeading6 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeadphoneOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeadphones => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeadset => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartCrack => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartHandshake => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartPulse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHeartX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHexagon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHighlighter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHistory => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHospital => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHotel => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHourglass => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHouse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHouseCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHouseHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHousePlug => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHousePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuHouseWifi => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuImage => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuImageOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuImagePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuInbox => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuIndentDecrease => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuIndentIncrease => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuIndianRupee => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuInfinity => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuInfo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuInstagram => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuItalic => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuJapaneseYen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuKanban => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuKey => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuKeyRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuKeySquare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuKeyboard => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLandmark => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLanguages => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLaptop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLaptopMinimal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLaptopMinimalCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayers => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutDashboard => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutGrid => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutList => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutPanelLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutPanelTop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLayoutTemplate => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLeaf => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLifeBuoy => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLightbulb => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLink => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLinkedin => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuList => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListChecks => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListChevronsDownUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListChevronsUpDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListCollapse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListEnd => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListFilter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListFilterPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListOrdered => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListStart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListTodo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListTree => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuListX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLoader => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLoaderCircle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLocate => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLocateFixed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLocateOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLockKeyhole => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLockKeyholeOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLockOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLogIn => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuLogOut => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMagnet => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMail => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailClock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailWarning => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMailbox => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMails => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMap => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPin => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinCheckInside => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinHouse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinMinusInside => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinPlusInside => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinXInside => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPinned => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMapPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMars => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMaximize => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMaximize2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMedal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMegaphone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMemoryStick => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMenu => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleDashedCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleMore => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCirclePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleQuestionMark => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleReply => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleWarning => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageCircleX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDiff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareHeart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareMore => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquarePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareQuote => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareReply => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareShare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareWarning => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessageSquareX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessagesCircle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMessagesSquare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMic => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMicAudioLines => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMicOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMicSignal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMicVocal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMicrochip => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMilestone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMinimize => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMinimize2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitor => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCloud => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPause => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPc => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorPlay => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorSmartphone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorSpeaker => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorStop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMonitorX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoonStar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMountain => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMouse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMousePointer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMousePointerClick => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMove => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveDiagonal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveDiagonal2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveHorizontal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMoveVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMusic => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMusic2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMusic3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuMusic4 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuNavigation => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuNavigation2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuNetwork => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuNfc => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuNotebookPen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOctagon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOctagonAlert => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOctagonMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOctagonPause => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOctagonX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuOrbit => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackage => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackageCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackageOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackagePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackageSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPackageX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPaintBucket => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPaintbrush => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPalette => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottom => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomClose => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelBottomOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftClose => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelLeftRightDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightClose => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelRightOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelTop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopBottomDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopClose => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPanelTopOpen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPaperclip => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPartyPopper => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPause => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPawPrint => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPenTool => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPencil => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPentagon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPercent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhilippinePeso => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhoneCall => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhoneForwarded => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhoneIncoming => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhoneMissed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPhoneOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPiano => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPictureInPicture => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPiggyBank => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPilcrow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPilcrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPilcrowRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPill => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPin => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPinOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPipette => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlane => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlay => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlayOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlug => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlug2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlugZap => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPodcast => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPoundSterling => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPower => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPowerOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPresentation => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPrinter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuPuzzle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuQrCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuQuote => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRabbit => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRadar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRadio => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRadioOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRadioReceiver => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRainbow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuReceipt => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuReceiptText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRecycle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRedo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCcw => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCcwDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCw => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRefreshCwOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRegex => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRemoveFormatting => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRepeat => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRepeat1 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRepeat2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuReply => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuReplyAll => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRewind => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRocket => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRotateCcw => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRotateCw => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRoute => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRouteOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRouter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRows2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRows3 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRows4 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRss => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRuler => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuRussianRuble => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSaudiRiyal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSave => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScan => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScanLine => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScanQrCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSchool => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScissors => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScreenShare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuScrollText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSearchX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSend => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSendHorizontal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuServer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuServerCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuServerCrash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuServerOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuServerPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSettings => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShapes => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShield => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldAlert => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldBan => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldCogCorner => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldEllipsis => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldHalf => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldKeyhole => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldQuestionMark => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldUser => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShieldX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShoppingBag => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShoppingBasket => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCart => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCartMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShoppingCartPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShrink => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuShuffle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSigma => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignalHigh => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignalLow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignalMedium => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignalZero => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignature => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignpost => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSignpostBig => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSiren => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSkipBack => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSkipForward => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSlidersHorizontal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSmartphone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSmartphoneCharging => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSmartphoneNfc => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSnowflake => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSparkles => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSpeaker => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSpellCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSprayCan => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSprout => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquare => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutDownLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutDownRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowOutUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRightEnter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowRightExit => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUpLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareArrowUpRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareCheckBig => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareChevronUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareCode => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareDot => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquarePause => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquarePen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquarePlay => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquarePlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareSlash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareStop => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareTerminal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareUser => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareUserRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSquareX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStamp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarHalf => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStarX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStepBack => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStepForward => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStethoscope => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStickyNote => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStore => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuStrikethrough => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSubscript => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSun => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunDim => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunMedium => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunMoon => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunSnow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunrise => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSunset => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSuperscript => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSwissFranc => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuSwords => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTable => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTablet => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTag => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTagPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTagX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTags => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTarget => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTelescope => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTerminal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTextCursor => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTextInitial => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTextQuote => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTextSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuThermometer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuThermometerSun => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuThumbsDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuThumbsUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicket => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketPercent => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketSlash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTicketX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTimer => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTimerOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTimerReset => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuToggleLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuToggleRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTornado => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrafficCone => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrash => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrash2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrendingDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrendingUp => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrendingUpDown => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTriangle => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTriangleAlert => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTriangleDashed => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTriangleRight => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTrophy => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTruck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTurkishLira => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTv => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTvMinimal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuTwitter => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuType => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUmbrella => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUnderline => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUndo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUnfoldVertical => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUniversity => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUnlink => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUpload => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUsb => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUser => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserGroup => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserKey => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserLock => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserPen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundArrowLeft => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundCheck => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundGroup => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundKey => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundMinus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundPen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundPlus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserRoundX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserSearch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserShield => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserStar => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUserX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUsers => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUsersRound => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuUtensils => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVariable => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVault => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVenus => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVideo => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVideoOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVolume => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVolume1 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVolume2 => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVolumeOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuVolumeX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWallet => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWalletCards => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWalletMinimal => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWandSparkles => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWarehouse => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWatch => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWaypoints => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWebcam => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWebcamOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWebhook => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWebhookOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifi => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiCog => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiHigh => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiLow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiOff => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiPen => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiSync => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWifiZero => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWind => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWorkflow => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWrapText => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuWrench => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuX => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuZap => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuZoomIn => Library::Lucide,
            #[cfg(feature = "lucide")]
            Self::LuZoomOut => Library::Lucide,
            #[cfg(feature = "huge")]
            Self::HuActivity => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAddCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAddSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAlert02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAlertCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAlertDiamond => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAlertSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAnalytics01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAnalyticsDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAnalyticsUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAngry => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuApi => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuApple => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuApple01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleFinder => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleIntelligence => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleMusic => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleNews => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleReminder => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleStocks => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAppleVisionPro => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowAllDirection => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowDown02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowDownDouble => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowDownLeft01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowDownRight01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowDownToLine => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowLeft02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftDouble => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowLeftToLine => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowRight02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowRightDouble => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUp02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUpDouble => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUpDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUpLeft01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUpRight01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuArrowUpToLine => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAttachment01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuAward01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBackward01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeAlert => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeInfo => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgePlus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeQuestionMark => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBadgeX => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBank => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBarcode => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBehance02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBellDot => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBellMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBellPlus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBellRing => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBlocks => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBlogger => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBluesky => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBook01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBookOpen01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBookmark => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBookmarkCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBookmarkMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBookmarkRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBot => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBotOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBraces => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBriefcase01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBrowser => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBug01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuBuilding01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalculator => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendar01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendarAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendarCheck01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendarMinus01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendarOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCalendarRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCamera01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCameraOff01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCancel01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCancelCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCancelSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChartLine => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChat01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChatGpt => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCheckCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCheckList => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCheckmarkCircle01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCheckmarkSquare01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChevronDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChevronLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChevronRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuChevronUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuClaude => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuClock01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCode => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCodeXml => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCoffee01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCoffee02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCoffee03 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCoffeeBeans => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCollapse => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCommand => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCommandLine => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCompass01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCompass02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuComponent => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuConfused => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCookie => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCopilot => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCopy => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCopyCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerDownLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerDownRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerLeftDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerLeftUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerRightDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerRightUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerUpLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCornerUpRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCoupon01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCpu => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCreditCard => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCursor01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuCursorPointer01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDashboard01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDashboard02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDashboard03 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDatabase01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDeepseek => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDelete02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDeliveryBox01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDeliveryTracking01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDeliveryTruck01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDiscord => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDiscountTag01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDownload => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuDribbble => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuEdit02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuExpand => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuEye => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuEyeOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFacebook => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFacebook01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFigma => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFile01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileBlock => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFileUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFilm01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFilter => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFilterAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFilterRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFingerPrint => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFingerPrintScan => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFire => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFlag01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFlagOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFlash => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFlashOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolder01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolderAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolderCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolderMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolderOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFolderRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuForward01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuFullScreen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGift => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGitBranch => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGitCommit => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGitFork => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGitMerge => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGitPullRequest => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGithub => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGlobe02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleDoc => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleDrive => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleGemini => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleHome => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleLens => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleMaps => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGooglePhotos => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGoogleSheet => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGridView => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGrok => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuGrok02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHandshake => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeadphoneOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeadphones => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeart => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeartAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeartCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeartMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeartOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHeartRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHelpCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHelpSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHome01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHome02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHourglass => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuHourglassOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuId => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuIdVerified => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuIdea01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuImage01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuImageAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuImageOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuImageRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuInformationCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuInformationDiamond => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuInformationSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuInstagram => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuInvoice01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKanban => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKey01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKey02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKeyboard => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKeyboardOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuKimiAi => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLaugh => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayers01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout03 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout04 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout05 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout06 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayout07 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignBottom => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutAlignTop => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutDashboard => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutGrid => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutList => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutPanelLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutPanelTop => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutTemplate => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutThreeColumn => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutThreeRow => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutTwoColumn => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLayoutTwoRow => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLeftToRightListBullet => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLeftToRightListNumber => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLightbulb => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLightbulbOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLink01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLinkOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLinkedin01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuListView => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLoading01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLoading02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLocation01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLocationAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLocationCheck01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLocationRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLockKeyhole => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLockKeyholeOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLockOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLockPassword => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLogin01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuLogout01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMail01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMailAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMailCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMailMinus01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMailOpen01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMailRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMastodon => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMaximizeScreen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMediumSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMegaphone01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMegaphoneOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMenu01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMenu02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMessage01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMic01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMicOff01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMicrosoft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMicrosoftAdmin => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMinimizeScreen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMinusSign => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMinusSignCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMinusSignSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMistral => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMoneyBag01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMoon01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMoreHorizontal => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMoreVertical => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMousePointerClick01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMusic01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuMusicNote01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNeutral => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNewTwitter => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNewTwitterRectangle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNewspaper => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNotebook01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNotification => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNotification02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNotificationOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuNotificationOff02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuOffice365 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPackageDelivered => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPaintBrush01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPalette => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelBottom => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelBottomClose => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelBottomOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelLeftClose => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelLeftOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelRightClose => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelRightOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelTop => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelTopClose => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPanelTopOpen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPassport => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPassportExpired => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPassportValid => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPasswordValidation => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPause => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPaymentSuccess01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPen01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPencil => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPencilOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPercent => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPerplexityAi => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPhone => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPhoneIncoming => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPhoneMissed => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPhoneOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPhoneOutgoing => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPinterest => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPlay => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPlaylist01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPodcast => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPrinter => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuPrinterOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuQrCode01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuQrCodeScan => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuQuote => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuQwen => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuReceipt => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuReddit => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRedo => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRefresh01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRepeat => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRepeatOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRepeatOne01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRepository => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuReturnRequest => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuRocket01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSad01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSave => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSaveOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuScan => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuScissor01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuScroll01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSearch => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSecurityBlock => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSecurityCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSecurityLock => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSecurityWarning => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSend => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuServer => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuServerOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSettings01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSettings02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShare01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShield01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShield02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldAlert => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldPlus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShieldX => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBag01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagAdd => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagCheck => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBagRemove => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasket01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasketAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingBasketRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingCart01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartCheck01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShoppingCartRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuShuffle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSidebarBottom => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSidebarLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSidebarRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSidebarTop => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSiri => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSiriNew => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSkype => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSlack => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSlidersHorizontal => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSlidersVertical => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSmile => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSnapchat => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSorting01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSortingDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSortingUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSparkle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSparkles => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSpeaker01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSpotify => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStar => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStarOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStop => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStore01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStoreAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuStoreRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuSun01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTable => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTag01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTarget01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTask01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTaskAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTaskRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTelegram => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTerminal => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuText => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextAlignCenter => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextAlignJustify => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextAlignLeft => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextAlignRight => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextBold => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextFont => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextIndentLess => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextIndentMore => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextItalic => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextStrikethrough => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTextUnderline => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuThreads => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuThreadsRectangle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuThumbsDown => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuThumbsUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTiktok => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTimer01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTimerOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTimerReset => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuToggleOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuToggleOn => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTrophy => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTwitch => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTwitter => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuTwitterSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUndo => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUpload01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUser => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserBlock01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserCheck01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserCircle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserGroup => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserMinus01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuUserSettings01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVideo01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVideo02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVideoOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVkSquare => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolume01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeHigh => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeMinus => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeMute01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeMute02 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuVolumeUp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWallet01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWalletAdd01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWalletRemove01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWaze => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWebhook => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWebhookOff => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWhatsapp => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWifi01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWifiOff01 => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWindowsNew => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWindowsOld => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWorkflow => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWpsOffice => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuWpsOfficeRectangle => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuYoutube => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuZoomIn => Library::Huge,
            #[cfg(feature = "huge")]
            Self::HuZoomOut => Library::Huge,
        }
    }

    /// Returns the registry ID (e.g. `"lu-bell-ring"` or `"hu-bell-ring"`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        self.def().id
    }

    /// Returns the short icon name (e.g. `"bell-ring"`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.def().name
    }

    /// Looks up an icon by its registry ID (e.g. `"lu-settings"`) or short name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|icon| icon.id() == id || icon.name() == id)
    }

    /// Returns an iterator over all icons matching `query` (case-insensitive substring).
    pub fn search(query: &str) -> impl Iterator<Item = Self> + '_ {
        let q = query.trim().to_ascii_lowercase();
        Self::ALL.iter().copied().filter(move |icon| {
            q.is_empty() || icon.name().contains(&q) || icon.id().contains(&q)
        })
    }
}
