use gpui::{
    App, AppContext, Bounds, Context, Entity, EventEmitter, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions,
    div, px, rgb, size, white,
};
use gpui_platform::application;

/// 颜色选中事件，携带选中的 RGB 颜色值
pub struct ColorPicked(pub u32);

/// 颜色选择器组件
pub struct Picker;

// 声明 Picker 可以发出 ColorPicked 事件
impl EventEmitter<ColorPicked> for Picker {}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .gap_4()
            .children([0xf38ba8u32, 0xa6e3a1, 0xf9e2af].map(|color| {
                div()
                    .id(color as usize) // 有状态交互元素（on_click）需要唯一 ID
                    .size_16()
                    .rounded_lg()
                    .bg(rgb(color))
                    .cursor_pointer()
                    // 点击色块时向订阅者发射 ColorPicked 事件
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(ColorPicked(color))))
            }))
    }
}

/// 颜色预览组件
pub struct Preview {
    pub color: u32,
}

impl Preview {
    pub fn new(picker: &Entity<Picker>, cx: &mut Context<Self>) -> Self {
        // 订阅 Picker 发出的 ColorPicked 事件，收到后更新颜色并触发重新渲染
        cx.subscribe(picker, |this, _, event: &ColorPicked, cx| {
            this.color = event.0;
            cx.notify();
        })
        .detach(); // 订阅脱离实体，交由 GPUI 持有保活，否则 Preview 自己加句柄字段持有保活

        Self { color: 0x89b4fa }
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            .child(div().w(px(160.)).h(px(80.)).rounded_lg().bg(rgb(self.color)))
            .child(format!("#{:06x}", self.color))
    }
}

/// 根视图：组合 Picker 和 Preview 两个子实体
pub struct Root {
    picker: Entity<Picker>,
    preview: Entity<Preview>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_6()
            .size_full()
            .bg(white())
            .child(self.preview.clone())
            .child(self.picker.clone())
    }
}

fn main() {
    // 启动 GPUI 应用，传入应用上下文 cx
    application().run(|cx: &mut App| {
        // 窗口位置：居中
        let bounds = Bounds::centered(None, size(px(500.), px(300.)), cx);

        // 窗口选项
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        // 打开窗口并创建根视图及其子组件（gpui 0.3 中 open_window 返回 Task，需调用 detach）
        cx.open_window(options, |_, cx| {
            let picker = cx.new(|_| Picker);
            let preview = cx.new(|cx| Preview::new(&picker, cx));
            cx.new(|_| Root { picker, preview })
        })
        .detach(); // 分离到 GPUI 后台执行
    });
}
