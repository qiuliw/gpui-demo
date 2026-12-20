use std::ops::Bound;

use gpui::{App, AppContext, Bounds, ParentElement, Render, Styled, WindowBounds, WindowOptions, div, px, size, white};
use gpui_platform::application;
use gpui_util::TryFutureExt;

fn main() {
    // 启动 GPUI 应用，传入应用上下文 cx
    application().run(|cx: &mut App| {
        // 计算居中窗口的位置和大小：宽 500px，高 300px
        let bounds = Bounds::centered( // 位置居中
            None,
            size(px(500.), px(300.)), // 大小
            cx);
        
        // 配置窗口选项：使用普通窗口模式，其余保持默认
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        
        // 打开窗口，并在窗口中创建渲染 Hello 组件的实例
        cx.open_window(options, 
            |_, cx| 
                cx.new(|_| Hello)
        ).detach();
    });
}

// 定义一个组件
pub struct Hello;

impl Render for Hello {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut gpui::prelude::Context<Self>) -> impl gpui::prelude::IntoElement {
        div() // 类 tailwind 直接扁平描述样式
            .size_full().flex().text_color(white()) 
            .items_center().justify_center()
            .child("Hello, GPUI!")
    }
}