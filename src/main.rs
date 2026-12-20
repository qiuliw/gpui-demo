use std::ops::Bound;

use gpui::{
    App, AppContext, Bounds, ParentElement, Render, Styled, WindowBounds, WindowOptions, div, px,
    size, white,
};
use gpui_platform::application;
use gpui_util::TryFutureExt;

fn main() {
    // 启动 GPUI 应用，传入应用上下文 cx
    application().run(|cx: &mut App| {
        // 窗口位置：居中
        let bounds = Bounds::centered(
            None,
            size(px(500.), px(300.)), // 大小
            cx,
        );

        // 窗口选项
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)), // 窗口位置
            ..Default::default()                                 // 窗口模式
        };

        // 打开窗口
        cx.open_window(
            options,                   // 窗口选项
            |_, cx| cx.new(|_| Hello), // 组件创建闭包
        )
        .detach();
    });
}

// 定义一个组件
pub struct Hello;

// 组件渲染器
impl Render for Hello {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::prelude::Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        div() // 类 tailwind 直接描述样式
            .size_full()
            .flex()
            .text_color(white())
            .items_center()
            .justify_center()
            .child("Hello, GPUI!")
    }
}
