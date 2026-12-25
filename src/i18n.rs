use crate::model::{Accessory, Animal, Pattern};
use crate::pose::Act;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    ZhTw,
    ZhCn,
    Ja,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::ZhTw, Lang::ZhCn, Lang::Ja];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::ZhTw => "zh-TW",
            Lang::ZhCn => "zh-CN",
            Lang::Ja => "ja",
        }
    }

    pub fn native(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::ZhTw => "繁體中文",
            Lang::ZhCn => "简体中文",
            Lang::Ja => "日本語",
        }
    }

    pub fn parse(code: &str) -> Self {
        match code {
            "zh-TW" | "zh-HK" | "zh-MO" => Lang::ZhTw,
            "zh-CN" | "zh-SG" => Lang::ZhCn,
            "ja" => Lang::Ja,
            "en" => Lang::En,
            _ => detect(),
        }
    }

    pub fn index(self) -> i32 {
        Self::ALL.iter().position(|l| *l == self).unwrap_or(0) as i32
    }
}

pub fn detect() -> Lang {
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    match id & 0x3ff {
        0x04 => match id {
            0x0404 | 0x0c04 | 0x1404 => Lang::ZhTw,
            _ => Lang::ZhCn,
        },
        0x11 => Lang::Ja,
        _ => Lang::En,
    }
}

pub struct Tr {
    pub on: &'static str,
    pub off: &'static str,
    pub style: &'static str,
    pub cursor: &'static str,
    pub name: &'static str,
    pub character: &'static str,
    pub builtin_note: &'static str,
    pub emoji: &'static str,
    pub emoji_note: &'static str,
    pub picture: &'static str,
    pub coat: &'static str,
    pub pattern: &'static str,
    pub main_colour: &'static str,
    pub second_colour: &'static str,
    pub inner: &'static str,
    pub face: &'static str,
    pub eyes: &'static str,
    pub pupils: &'static str,
    pub eye_size: &'static str,
    pub pupil_size: &'static str,
    pub nose: &'static str,
    pub shape: &'static str,
    pub body: &'static str,
    pub head: &'static str,
    pub ears: &'static str,
    pub tail: &'static str,
    pub fluff: &'static str,
    pub extras: &'static str,
    pub wearing: &'static str,
    pub wear_colour: &'static str,
    pub sticker: &'static str,
    pub edge_colour: &'static str,
    pub edge_width: &'static str,
    pub says: &'static str,
    pub accent: &'static str,
    pub size: &'static str,
    pub opacity: &'static str,
    pub hide: &'static str,
    pub dot: &'static str,
    pub typing: &'static str,
    pub follow_caret: &'static str,
    pub naps: &'static str,
    pub sounds: &'static str,
    pub volume: &'static str,
    pub run_speed: &'static str,
    pub login: &'static str,
    pub reacts: &'static str,
    pub react_note: &'static str,
    pub hotkey: &'static str,
    pub styles: &'static str,
    pub surprise: &'static str,
    pub copy: &'static str,
    pub delete: &'static str,
    pub delete_title: &'static str,
    pub delete_ask: &'static str,
    pub drag: &'static str,
    pub bones: &'static str,
    pub enable: &'static str,
    pub yarn_out: &'static str,
    pub yarn_in: &'static str,
    pub customize: &'static str,
    pub autostart: &'static str,
    pub quit: &'static str,
    pub animals: [&'static str; 6],
    pub patterns: [&'static str; 6],
    pub accessories: [&'static str; 4],
    pub acts: [&'static str; 16],
}

const EN: Tr = Tr {
    on: "On", off: "Off", style: "Style", cursor: "Cursor", name: "Name", character: "Character",
    builtin_note: "Change anything to start your own copy.", emoji: "Emoji",
    emoji_note: "Press the Windows key and the full stop key (.) for the emoji list.",
    picture: "Use my own picture…", coat: "Coat", pattern: "Pattern", main_colour: "Main colour",
    second_colour: "Second colour", inner: "Inside of ears", face: "Face", eyes: "Eyes", pupils: "Pupils",
    eye_size: "Eye size", pupil_size: "Pupil size", nose: "Nose", shape: "Shape", body: "Body", head: "Head",
    ears: "Ears", tail: "Tail", fluff: "Tail fluff", extras: "Extras", wearing: "Wearing",
    wear_colour: "Its colour", sticker: "Sticker", edge_colour: "Edge colour", edge_width: "Edge width",
    says: "Says", accent: "Hearts and stars", size: "Size", opacity: "Opacity",
    hide: "Hide the normal arrow", dot: "Show a dot where you click", typing: "Step aside while I type", follow_caret: "Follow text cursor",
    naps: "Nap when I'm away", sounds: "Sound effects", volume: "Volume", run_speed: "Run speed",
    login: "Open when I sign in", reacts: "What it reacts to",
    react_note: "Click: taps with a paw\nDrag: pulls with both paws\nScroll: rolls up\nVolume keys: talks\nGentle shake: purrs\nHard shake: gets dizzy\nAn app opening: waits with you\nLeft alone: sits, then sleeps",
    hotkey: "Ctrl + Alt + Win + C turns PawCursor on or off from anywhere.",
    styles: "Styles", surprise: "Surprise me", copy: "Copy this style", delete: "Delete",
    delete_title: "Delete style", delete_ask: "Delete “{name}”? You can't get it back.",
    drag: "Drag to turn", bones: "Show bones", enable: "Enable / Disable",
    yarn_out: "Throw a ball of yarn", yarn_in: "Put the yarn away", customize: "Customize…",
    autostart: "Start with Windows", quit: "Quit",
    animals: ["Cat", "Fox", "Bunny", "Bear", "Dog", "Picture / emoji"],
    patterns: ["Solid", "Tabby stripes", "Tuxedo", "Patches", "Dark points", "Spots"],
    accessories: ["None", "Collar and bell", "Bow", "Santa hat"],
    acts: ["Idle", "Walk", "Run", "Sit", "Loading", "Sleep", "Wake up", "Left paw", "Right paw", "Both paws", "Drag", "Spin and fall", "Purr and turn", "Stretch", "Talk", "Roll"],
};

const ZH_TW: Tr = Tr {
    on: "開", off: "關", style: "造型", cursor: "游標", name: "名稱", character: "角色",
    builtin_note: "改任何一項就會開始你自己的複本。", emoji: "表情符號",
    emoji_note: "按 Windows 鍵和句點鍵 (.) 打開表情符號清單。",
    picture: "使用我自己的圖片…", coat: "毛色", pattern: "花紋", main_colour: "主色",
    second_colour: "副色", inner: "耳朵內側", face: "臉", eyes: "眼睛", pupils: "瞳孔",
    eye_size: "眼睛大小", pupil_size: "瞳孔大小", nose: "鼻子", shape: "體型", body: "身體", head: "頭",
    ears: "耳朵", tail: "尾巴", fluff: "尾巴蓬鬆", extras: "配件", wearing: "穿戴",
    wear_colour: "配件顏色", sticker: "貼紙", edge_colour: "邊框顏色", edge_width: "邊框粗細",
    says: "說話", accent: "愛心和星星", size: "大小", opacity: "不透明度",
    hide: "隱藏原本的箭頭", dot: "點擊時顯示圓點", typing: "打字時先讓開", follow_caret: "跟隨輸入游標",
    naps: "離開時小睡", sounds: "音效", volume: "音量", run_speed: "跑步速度",
    login: "登入時開啟", reacts: "它會回應這些動作",
    react_note: "點擊：用爪子拍一下\n拖曳：兩隻前腳按住\n滾輪：捲起來\n音量鍵：說話\n輕輕搖：呼嚕\n用力搖：頭暈\n程式開啟：陪你等\n沒人理：坐下，然後睡著",
    hotkey: "Ctrl + Alt + Win + C 可在任何地方開關 PawCursor。",
    styles: "造型", surprise: "驚喜一下", copy: "複製這個造型", delete: "刪除",
    delete_title: "刪除造型", delete_ask: "要刪除「{name}」嗎？刪了就回不來。",
    drag: "拖曳轉向", bones: "顯示骨架", enable: "啟用 / 停用",
    yarn_out: "丟一顆毛線球", yarn_in: "收起毛線球", customize: "自定…",
    autostart: "開機時啟動", quit: "結束",
    animals: ["貓", "狐狸", "兔子", "熊", "狗", "圖片 / 表情"],
    patterns: ["單色", "虎斑", "賓士", "斑塊", "重點色", "斑點"],
    accessories: ["無", "項圈和鈴鐺", "蝴蝶結", "聖誕帽"],
    acts: ["待機", "走路", "跑步", "坐下", "載入中", "睡覺", "醒來", "左掌", "右掌", "雙掌", "拖曳", "旋轉跌落", "呼嚕轉身", "伸懶腰", "說話", "翻滾"],
};

const ZH_CN: Tr = Tr {
    on: "开", off: "关", style: "造型", cursor: "光标", name: "名称", character: "角色",
    builtin_note: "改任何一项就会开始你自己的副本。", emoji: "表情符号",
    emoji_note: "按 Windows 键和句点键 (.) 打开表情符号列表。",
    picture: "使用我自己的图片…", coat: "毛色", pattern: "花纹", main_colour: "主色",
    second_colour: "副色", inner: "耳朵内侧", face: "脸", eyes: "眼睛", pupils: "瞳孔",
    eye_size: "眼睛大小", pupil_size: "瞳孔大小", nose: "鼻子", shape: "体型", body: "身体", head: "头",
    ears: "耳朵", tail: "尾巴", fluff: "尾巴蓬松", extras: "配件", wearing: "穿戴",
    wear_colour: "配件颜色", sticker: "贴纸", edge_colour: "边框颜色", edge_width: "边框粗细",
    says: "说话", accent: "爱心和星星", size: "大小", opacity: "不透明度",
    hide: "隐藏原来的箭头", dot: "点击时显示圆点", typing: "打字时先让开", follow_caret: "跟随输入光标",
    naps: "离开时小睡", sounds: "音效", volume: "音量", run_speed: "跑步速度",
    login: "登录时打开", reacts: "它会回应这些动作",
    react_note: "点击：用爪子拍一下\n拖曳：两只前脚按住\n滚轮：卷起来\n音量键：说话\n轻轻摇：呼噜\n用力摇：头晕\n程序打开：陪你等\n没人理：坐下，然后睡着",
    hotkey: "Ctrl + Alt + Win + C 可在任何地方开关 PawCursor。",
    styles: "造型", surprise: "惊喜一下", copy: "复制这个造型", delete: "删除",
    delete_title: "删除造型", delete_ask: "要删除“{name}”吗？删了就回不来。",
    drag: "拖曳转向", bones: "显示骨架", enable: "启用 / 停用",
    yarn_out: "丢一颗毛线球", yarn_in: "收起毛线球", customize: "自定义…",
    autostart: "开机时启动", quit: "退出",
    animals: ["猫", "狐狸", "兔子", "熊", "狗", "图片 / 表情"],
    patterns: ["单色", "虎斑", "奶牛", "斑块", "重点色", "斑点"],
    accessories: ["无", "项圈和铃铛", "蝴蝶结", "圣诞帽"],
    acts: ["待机", "走路", "跑步", "坐下", "加载中", "睡觉", "醒来", "左掌", "右掌", "双掌", "拖曳", "旋转跌落", "呼噜转身", "伸懒腰", "说话", "翻滚"],
};

const JA: Tr = Tr {
    on: "オン", off: "オフ", style: "スタイル", cursor: "カーソル", name: "名前", character: "キャラクター",
    builtin_note: "どれかを変えると、自分用のコピーが始まります。", emoji: "絵文字",
    emoji_note: "Windows キーとピリオド (.) で絵文字一覧を開けます。",
    picture: "自分の画像を使う…", coat: "毛並み", pattern: "模様", main_colour: "メインカラー",
    second_colour: "サブカラー", inner: "耳の内側", face: "顔", eyes: "目", pupils: "瞳",
    eye_size: "目の大きさ", pupil_size: "瞳の大きさ", nose: "鼻", shape: "体型", body: "胴体", head: "頭",
    ears: "耳", tail: "しっぽ", fluff: "しっぽのふさふさ", extras: "おまけ", wearing: "装着",
    wear_colour: "その色", sticker: "ステッカー", edge_colour: "ふちの色", edge_width: "ふちの太さ",
    says: "セリフ", accent: "ハートと星", size: "大きさ", opacity: "不透明度",
    hide: "通常の矢印を隠す", dot: "クリック位置に点を出す", typing: "入力中はどく", follow_caret: "入力カーソルを追う",
    naps: "離席中は昼寝", sounds: "効果音", volume: "音量", run_speed: "走る速さ",
    login: "サインイン時に開く", reacts: "反応すること",
    react_note: "クリック：前足でタップ\nドラッグ：両前足で押さえる\nスクロール：丸まる\n音量キー：しゃべる\nやさしく振る：ゴロゴロ\n強く振る：目が回る\nアプリ起動：一緒に待つ\n放置：座って、それから眠る",
    hotkey: "Ctrl + Alt + Win + C でどこからでも PawCursor をオンオフできます。",
    styles: "スタイル", surprise: "おまかせ", copy: "このスタイルを複製", delete: "削除",
    delete_title: "スタイルを削除", delete_ask: "「{name}」を削除しますか？元に戻せません。",
    drag: "ドラッグで回転", bones: "ボーンを表示", enable: "有効 / 無効",
    yarn_out: "毛糸玉を投げる", yarn_in: "毛糸玉をしまう", customize: "カスタマイズ…",
    autostart: "Windows 起動時に開く", quit: "終了",
    animals: ["猫", "キツネ", "ウサギ", "クマ", "犬", "画像 / 絵文字"],
    patterns: ["単色", "キジトラ", "タキシード", "ぶち", "ポイント", "斑点"],
    accessories: ["なし", "首輪と鈴", "リボン", "サンタ帽"],
    acts: ["待機", "歩く", "走る", "座る", "読み込み", "眠る", "起きる", "左前足", "右前足", "両前足", "ドラッグ", "回転落下", "ゴロゴロ回転", "伸び", "話す", "転がる"],
};

pub fn tr(lang: Lang) -> &'static Tr {
    match lang {
        Lang::En => &EN,
        Lang::ZhTw => &ZH_TW,
        Lang::ZhCn => &ZH_CN,
        Lang::Ja => &JA,
    }
}

pub fn animal(lang: Lang, a: Animal) -> &'static str {
    tr(lang).animals[a.index()]
}
pub fn pattern(lang: Lang, p: Pattern) -> &'static str {
    tr(lang).patterns[p as usize]
}
pub fn accessory(lang: Lang, a: Accessory) -> &'static str {
    tr(lang).accessories[a as usize]
}
pub fn act(lang: Lang, a: Act) -> &'static str {
    tr(lang).acts[a as usize]
}
