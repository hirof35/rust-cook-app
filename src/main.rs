use eframe::egui;
use std::time::{Duration, Instant};

// タイマー管理構造体
struct KitchenTimer {
    name: String,
    start_time: Instant,
    target_duration: Duration,
    is_finished: bool,
}

impl KitchenTimer {
    fn new(name: String, seconds: u64) -> Self {
        Self {
            name,
            start_time: Instant::now(),
            target_duration: Duration::from_secs(seconds),
            is_finished: false,
        }
    }

    fn remaining_secs(&self) -> u64 {
        let elapsed = self.start_time.elapsed();
        self.target_duration.as_secs().saturating_sub(elapsed.as_secs())
    }
}

// レシピの工程構造体
#[derive(Clone)]
struct RecipeStep {
    text: String,
    timer_seconds: Option<u64>,
}

// レシピ全体の構造体
struct Recipe {
    name: String,
    steps: Vec<RecipeStep>,
}

// アプリの全体状態を管理する構造体
struct KitchenApp {
    recipes: Vec<Recipe>,
    selected_recipe_index: usize,
    active_timers: Vec<KitchenTimer>,
    
    // レシピ入力フォーム用のバッファ
    new_recipe_name: String,
    new_step_text: String,
    new_step_minutes: String,
    temp_steps: Vec<RecipeStep>,
}

impl Default for KitchenApp {
    fn default() -> Self {
        let carbonara = Recipe {
            name: "本格カルボナーラ".to_string(),
            steps: vec![
                RecipeStep { text: "パンチェッタをカリカリに炒める".to_string(), timer_seconds: Some(300) },
                RecipeStep { text: "パスタをアルデンテに茹でる".to_string(), timer_seconds: Some(480) },
                RecipeStep { text: "ソースと和えて仕上げる".to_string(), timer_seconds: None },
            ],
        };

        Self {
            recipes: vec![carbonara],
            selected_recipe_index: 0,
            active_timers: Vec::new(),
            new_recipe_name: String::new(),
            new_step_text: String::new(),
            new_step_minutes: String::new(),
            temp_steps: Vec::new(),
        }
    }
}

impl eframe::App for KitchenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.active_timers.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // --- 上部：レシピセレクター ＆ レシピ全体の削除 ---
            let mut recipe_to_remove = None;
            
            ui.horizontal(|ui| {
                ui.label("📖 レシピを選択:");
                for (i, recipe) in self.recipes.iter().enumerate() {
                    ui.selectable_value(&mut self.selected_recipe_index, i, &recipe.name);
                }
                
                ui.add_space(20.0);
                // 【追加】現在選択中のレシピを削除するボタン
                if self.recipes.len() > 1 { // 最低1つはレシピを残す仕様
                    if ui.button("🗑 このレシピ名を削除").clicked() {
                        recipe_to_remove = Some(self.selected_recipe_index);
                    }
                }
            });
            
            // 安全なタイミングでレシピを削除
            if let Some(idx) = recipe_to_remove {
                self.recipes.remove(idx);
                // インデックスの境界外エラーを防ぐ調整
                self.selected_recipe_index = self.recipes.len() - 1;
            }
            
            ui.separator();

            // 現在選択されているレシピ
            let current_recipe = &self.recipes[self.selected_recipe_index];
            ui.heading(format!("🍳 料理: {}", current_recipe.name));
            ui.add_space(10.0);

            // メインコンテンツ（左右分割）
            let mut step_to_remove = None; // 【追加】既存の工程を削除するための変数

            ui.columns(2, |columns| {
                // --- 左側：レシピ表示 ＆ 各工程の削除 ---
                let left = &mut columns[0];
                left.label("【作り方】");
                
                // 内部書き換えを行うため、不変参照を一度コピー（またはインデックスで管理）
                let current_recipe = &self.recipes[self.selected_recipe_index];
                
                for (i, step) in current_recipe.steps.iter().enumerate() {
                    left.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(format!("{}. {}", i + 1, step.text));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // 【追加】工程個別の削除ボタン
                                if ui.small_button("❌").clicked() {
                                    step_to_remove = Some(i);
                                }
                            });
                        });
                        
                        if let Some(seconds) = step.timer_seconds {
                            if ui.button(format!("⏱ {:.1}分計る", seconds as f32 / 60.0)).clicked() {
                                self.active_timers.push(KitchenTimer::new(step.text.clone(), seconds));
                            }
                        }
                    });
                    left.add_space(5.0);
                }

                // --- 右側：並列タイマー監視 ---
                let right = &mut columns[1];
                right.label("⏰ 稼働中のタイマー");

                let mut timer_to_remove = None;
                for (i, timer) in self.active_timers.iter_mut().enumerate() {
                    let rem = timer.remaining_secs();

                    right.group(|ui| {
                        ui.strong(&timer.name);
                        let time_str = format!("{:02}:{:02}", rem / 60, rem % 60);
                        if rem == 0 {
                            ui.colored_label(egui::Color32::RED, format!("{} [時間です！]", time_str));
                            timer.is_finished = true;
                        } else {
                            ui.label(time_str);
                        }

                        if timer.is_finished {
                            if ui.button("OK").clicked() {
                                timer_to_remove = Some(i);
                            }
                        }
                    });
                    right.add_space(5.0);
                }
                if let Some(index) = timer_to_remove {
                    self.active_timers.remove(index);
                }
            });

            // 【追加】すべてのUI描画の後に、安全に工程を削除する
            if let Some(idx) = step_to_remove {
                self.recipes[self.selected_recipe_index].steps.remove(idx);
            }

            ui.add_space(20.0);
            ui.separator();

            // --- 下部：新規レシピ入力追加フォーム ---
            ui.collapsing("➕ 新しいレシピを追加する", |ui| {
                ui.horizontal(|ui| {
                    ui.label("料理名:");
                    ui.text_edit_singleline(&mut self.new_recipe_name);
                });

                let mut temp_step_to_remove = None; // 新規入力中の一時工程用削除変数

                ui.group(|ui| {
                    ui.label("工程の追加:");
                    ui.horizontal(|ui| {
                        ui.label("内容:");
                        ui.text_edit_singleline(&mut self.new_step_text);
                        ui.label("タイマー(分・任意):");
                        ui.add(egui::TextEdit::singleline(&mut self.new_step_minutes).desired_width(50.0));
                        
                        if ui.button("工程をリストへ").clicked() && !self.new_step_text.is_empty() {
                            let timer_seconds = self.new_step_minutes.parse::<f32>().ok().map(|m| (m * 60.0) as u64);
                            
                            self.temp_steps.push(RecipeStep {
                                text: self.new_step_text.clone(),
                                timer_seconds,
                            });
                            self.new_step_text.clear();
                            self.new_step_minutes.clear();
                        }
                    });

                    // 現在入力途中の工程プレビュー
                    if !self.temp_steps.is_empty() {
                        ui.add_space(5.0);
                        ui.label("📝 追加予定の工程 (クリックで削除):");
                        for (idx, t_step) in self.temp_steps.iter().enumerate() {
                            let t_str = t_step.timer_seconds.map_or("なし".to_string(), |s| format!("{:.1}分", s as f32 / 60.0));
                            
                            // 【追加】入力中の工程をミスした際に個別で消せるボタン
                            ui.horizontal(|ui| {
                                ui.small(format!("{}. {} (タイマー: {})", idx + 1, t_step.text, t_str));
                                if ui.small_button("❌").clicked() {
                                    temp_step_to_remove = Some(idx);
                                }
                            });
                        }
                    }
                });

                // 入力中の一時工程を安全に削除
                if let Some(idx) = temp_step_to_remove {
                    self.temp_steps.remove(idx);
                }

                ui.add_space(5.0);
                if ui.button("💾 このレシピを登録").clicked() && !self.new_recipe_name.is_empty() && !self.temp_steps.is_empty() {
                    let new_recipe = Recipe {
                        name: self.new_recipe_name.clone(),
                        steps: self.temp_steps.clone(),
                    };
                    self.recipes.push(new_recipe);
                    
                    self.selected_recipe_index = self.recipes.len() - 1;
                    self.new_recipe_name.clear();
                    self.temp_steps.clear();
                }
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 650.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "Kitchen Assistant (Rust Edition)",
        native_options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\msgothic.ttc") {
                fonts.font_data.insert("japanese".to_owned(), egui::FontData::from_owned(font_data));
                fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "japanese".to_owned());
                fonts.families.get_mut(&egui::FontFamily::Monospace).unwrap().insert(0, "japanese".to_owned());
                cc.egui_ctx.set_fonts(fonts);
            }
            Box::new(KitchenApp::default())
        }),
    )
}