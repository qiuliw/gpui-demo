use gpui::{
    App, AppContext, Bounds, InteractiveElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, WindowBounds, WindowOptions, black, div, px, rgb, size, white,
};
use gpui_platform::application;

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
            options,                                  // 窗口选项
            |_, cx| cx.new(|_| Counter { count: 0 }), // 组件创建闭包
        )
        .detach();
    });
}

// 面板布局
fn panel() -> gpui::Div {
    div()
        .flex() //启用 Flex 布局。
        .flex_col() // 纵向排列子元素。
        .items_center() // 水平居中
        .justify_center() // 垂直居中
        .size_full() // 布满父元素
        .bg(white())
}

pub struct Counter {
    pub count: u32,
}

impl Render for Counter {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::prelude::Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        panel()
            // 内部子元素
            .child(format!("Count: {}", self.count))
            .child(
                div()
                    .id("btn")
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(0x89b4fa))
                    .child("+1")
                    .on_click(
                        // 关联的事件监听器
                        cx.listener(|this, _, _, cx| {
                            // 修改组件状态，计数加一
                            this.count += 1;
                            // 通知 GPUI 状态已变化，触发组件重新渲染
                            cx.notify();
                        }),
                    ),
            )
    }
}
