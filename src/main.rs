use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, AppContext, Bounds, Context, IntoElement, ParentElement, Render,
    Styled, Window, WindowBounds, WindowOptions, bounce, div, ease_in_out, px, rgb, size, white,
};
use gpui_platform::application;

fn main() {
    // 启动 GPUI 应用，传入应用上下文 cx
    application().run(|cx: &mut App| {
        // 窗口位置：居中
        let bounds = Bounds::centered(
            None,
            size(px(800.), px(240.)), // 大小
            cx,
        );

        // 窗口选项
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)), // 窗口位置
            ..Default::default()                                 // 窗口模式
        };

        // 打开窗口
        cx.open_window(
            options,                  // 窗口选项
            |_, cx| cx.new(|_| Root), // 组件创建闭包
        )
        .detach();
    });
}

struct Root;

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex() // 启用 Flex 布局
            .items_center() // 垂直居中
            .size_full() // 布满父元素
            .p_6()
            .bg(white())
            .child(
                div()
                    .size(px(80.)) // 80.0 浮点数简写
                    .rounded_full() // 圆
                    .bg(rgb(0xf38ba8))
                    // 动画
                    .with_animation(
                        "bounce", // 动画 ID
                        Animation::new(Duration::from_secs(2)) // 动画周期为 2 秒
                            .repeat() // 循环播放
                            .with_animation(
                                "bounce", // 动画 ID
                                Animation::new(Duration::from_secs(2)) // 动画周期为 2 秒
                                    .repeat() // 循环播放
                                    .with_easing(bounce(ease_in_out)), // 往返缓动效果
                                |ball, delta| {
                                    // ball: 被施加动画的元素
                                    // delta: 进度插值 (0.0 ~ 1.0)
                                    // 不是直接移动元素，而是用布局来移动它
                                    ball.ml(px(600.) * delta) // 根据动画进度调整左外边距
                                },
                            )
                    ),
            )
    }
}
