// 引入 cpui 的公开类型：App 是应用 trait，Ui 用来声明界面
use cpui::{App, Bitmap, Color, Date, Frame, IconName, Locale, Options, Place, Rect, Shortcut, Style, TableColumn, Ui};

// 自定义绘制区域的标签：App::paint 收到这个标签时画出示例内容
const CUSTOM_TAG: u32 = 0;

// 应用状态：即时模式 UI 里，每个可变的组件都要把值存在这里
struct Gallery {
    // 顶层分类标签页当前选中的序号
    tab: usize,

    // 图片与头像共用的位图，首次使用时生成并缓存
    picture: Option<Bitmap>,

    // 按钮被点击的次数
    clicks: u32,

    // 切换按钮的按下状态
    bold: bool,
    // 切换按钮组选中的序号，None 表示没有选中
    align: Option<u8>,
    // 复选框的勾选状态
    agree: bool,
    // 单选框选中的方案序号
    plan: u8,
    // 开关的开关状态
    notify: bool,
    // 滑块的当前值
    volume: f64,
    // 范围滑块的两个端点
    price: (u32, u32),
    // 颜色选择器选中的颜色
    color: Color,
    // 数字输入框里的座位数
    seats: i32,
    // 文本输入框里的文字
    name: String,
    // 多行文本框里的文字
    note: String,
    // 选择框选中的水果序号
    fruit: usize,
    // 组合框选中的城市，用静态字符串作键
    city: &'static str,
    // 日期选择器选中的日期，None 表示尚未选择
    due: Option<Date>,
    // 日历选中的日期
    day: Option<Date>,
    // 标签页组件自身的选中序号
    inner_tab: usize,
    // 侧栏项选中的页面序号
    page: u8,

    // 字段组件里的姓名
    full_name: String,
    // 表单里的姓名
    form_name: String,
    // 表单里的座位数
    form_seats: i32,

    // 树组件展开的文件夹序号
    folder: Option<u32>,

    // 浮层是否显示
    overlay: bool,
    // 可用宽度示例里的搜索词
    query: String,
    // 分栏组件左侧栏的宽度
    sidebar: f32,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            // 默认展示第一类组件
            tab: 0,
            // 位图延迟到第一次绘制时生成
            picture: None,
            // 按钮点击次数从零开始
            clicks: 0,
            // 切换按钮默认按下
            bold: true,
            // 切换按钮组默认选中第一个
            align: Some(0),
            // 复选框默认勾选
            agree: true,
            // 单选框默认选中第一个方案
            plan: 0,
            // 开关默认关闭
            notify: false,
            // 滑块默认在中间位置
            volume: 40.0,
            // 范围滑块默认的区间
            price: (200, 650),
            // 颜色选择器默认选中蓝色
            color: Color::hex(0x2563eb),
            // 数字输入框默认值
            seats: 3,
            // 文本输入框默认为空
            name: String::new(),
            // 多行文本框默认为空
            note: String::new(),
            // 选择框默认选中第一个
            fruit: 0,
            // 组合框默认未选择城市
            city: "",
            // 日期选择器默认未选择
            due: None,
            // 日历默认选中一个固定日期，Date::new 对无效日期返回 None
            day: Date::new(2026, 3, 9),
            // 标签页组件默认在第一页
            inner_tab: 0,
            // 侧栏项默认选中收件箱
            page: 0,
            // 字段默认为空
            full_name: String::new(),
            // 表单里的姓名默认为空
            form_name: String::new(),
            // 表单里的座位数默认值
            form_seats: 2,
            // 树默认未展开任何节点
            folder: None,
            // 浮层默认隐藏
            overlay: false,
            // 搜索词默认为空
            query: String::new(),
            // 分栏左侧默认宽度
            sidebar: 140.0,
        }
    }
}

// 生成一张用于「图片」和「头像」演示的位图：从红绿渐变里逐像素构造 RGBA
fn sample_bitmap() -> Bitmap {
    // 位图尺寸取 160×100
    let (w, h) = (160u32, 100u32);
    // 预分配四个通道的像素缓冲区
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    // 逐行生成像素
    for y in 0..h {
        // 逐列生成像素
        for x in 0..w {
            // 水平方向用红色通道做渐变
            let r = (x * 255 / (w - 1)) as u8;
            // 垂直方向用绿色通道做渐变
            let g = (y * 255 / (h - 1)) as u8;
            // 蓝色通道取固定值
            let b = 140;
            // 追加一个完全不透明的像素
            rgba.extend([r, g, b, 255]);
        }
    }
    // 由原始像素构造位图，尺寸与数据长度一致故不会失败
    Bitmap::from_rgba(w, h, rgba).expect("尺寸与像素数据一致")
}

// 每个组件一行：左边是组件名标签，右边是可交互的最小实例
fn item(ui: &mut Ui<'_>, name: &str, show: impl FnOnce(&mut Ui<'_>)) {
    // 一行横排，标签与实例之间留出间距
    ui.row().w_fill().gap(16).children(|ui| {
        // 标签单独占一列，对齐所有组件
        ui.column().w(120).children(|ui| {
            // 组件名保持小字号，只起标识作用
            ui.text(name).text_sm().font_semibold();
        });
        // 实例列留给组件本身
        ui.column().children(show);
    });
}

// 文字与展示：11 个组件，都是只读或视觉展示
fn texts(ui: &mut Ui<'_>, g: &mut Gallery) {
    // 文字：可选中、自动换行的正文
    item(ui, "文字", |ui| {
        ui.text("在 CPU 上合成的一段正文，可以选中，也会按容器宽度换行。").selectable();
    });
    // 图标：内置图标按文字颜色绘制
    item(ui, "图标", |ui| {
        ui.row().gap(12).children(|ui| {
            ui.icon(IconName::Folder);
            ui.icon(IconName::File);
            ui.icon(IconName::Check);
            ui.icon(IconName::Warning);
            ui.icon(IconName::Trash);
        });
    });
    // 图片：显示缓存的位图
    item(ui, "图片", |ui| {
        let picture = g.picture.get_or_insert_with(sample_bitmap);
        ui.image(picture).size(240, 150).alt("渐变示例图");
    });
    // 头像：有图片时显示图片，没有时显示姓名首字母
    item(ui, "头像", |ui| {
        let picture = g.picture.get_or_insert_with(sample_bitmap);
        ui.row().gap(12).children(|ui| {
            ui.avatar("Ada Lovelace").image(picture);
            ui.avatar("Grace Hopper");
            ui.avatar("Linus");
        });
    });
    // 徽章：五种语气
    item(ui, "徽章", |ui| {
        ui.row().gap(6).children(|ui| {
            ui.badge("默认");
            ui.badge("主要").primary();
            ui.badge("成功").success();
            ui.badge("警告").warning();
            ui.badge("危险").danger();
        });
    });
    // 提示条：一条成功提示
    item(ui, "提示条", |ui| {
        ui.alert("已重命名 12 个文件，可以撤销。").success();
    });
    // 按键：键盘快捷键样式
    item(ui, "按键", |ui| {
        ui.row().gap(6).children(|ui| {
            ui.kbd(Shortcut::command('k'));
            ui.kbd(Shortcut::command('s'));
        });
    });
    // 骨架屏：内容加载前的占位块
    item(ui, "骨架屏", |ui| {
        ui.column().w(240).gap(8).children(|ui| {
            ui.skeleton();
            ui.skeleton().w(160);
        });
    });
    // 加载指示器：旋转的加载动画
    item(ui, "加载指示器", |ui| {
        ui.row().gap(8).children(|ui| {
            ui.spinner();
            ui.text("加载中").muted();
        });
    });
    // 进度条：按给定比例绘制
    item(ui, "进度条", |ui| {
        ui.progress(0.62);
    });
    // 空状态：没有内容时的占位视图
    item(ui, "空状态", |ui| {
        ui.empty("还没有文件")
            .icon(IconName::Folder)
            .description("把文件拖到窗口里。");
    });
}

// 输入与控件：20 个组件，每个都绑定到 Gallery 的对应状态
fn inputs(ui: &mut Ui<'_>, g: &mut Gallery) {
    // 按钮：点击后累加计数，把次数显示在旁边
    item(ui, "按钮", |ui| {
        if ui.button("点击我").primary().clicked() {
            g.clicks += 1;
        }
        ui.text(format_args!("已点击 {} 次", g.clicks)).muted();
    });
    // 切换按钮：保持按下状态
    item(ui, "切换按钮", |ui| {
        ui.toggle(&mut g.bold, "粗体");
    });
    // 切换按钮组：三选一，再次点已选项可取消
    item(ui, "切换按钮组", |ui| {
        ui.toggle_group(&mut g.align).children(|group| {
            group.item(0, "左");
            group.item(1, "中");
            group.item(2, "右");
        });
    });
    // 复选框：勾选状态存在 state 里
    item(ui, "复选框", |ui| {
        ui.checkbox(&mut g.agree, "我已阅读并接受条款");
    });
    // 单选框：三个选项共用同一个值
    item(ui, "单选框", |ui| {
        ui.row().gap(16).children(|ui| {
            ui.radio(&mut g.plan, 0, "免费");
            ui.radio(&mut g.plan, 1, "专业");
            ui.radio(&mut g.plan, 2, "团队");
        });
    });
    // 开关：切换布尔值
    item(ui, "开关", |ui| {
        ui.switch(&mut g.notify, "消息通知");
    });
    // 滑块：在 0 到 100 之间按 1 步进
    item(ui, "滑块", |ui| {
        ui.slider(&mut g.volume, 0.0..=100.0).step(1.0);
    });
    // 范围滑块：两个滑块端点共用一个区间
    item(ui, "范围滑块", |ui| {
        ui.range_slider(&mut g.price.0, &mut g.price.1, 0..=1000).step(50);
    });
    // 颜色选择器：点开面板选择颜色
    item(ui, "颜色选择器", |ui| {
        ui.color_picker(&mut g.color);
    });
    // 数字输入框：限定在 1 到 99 之间
    item(ui, "数字输入框", |ui| {
        ui.number_input(&mut g.seats, 1..=99).w(120);
    });
    // 文本输入框：单行文本可直接输入
    item(ui, "文本输入框", |ui| {
        ui.text_input(&mut g.name).placeholder("在这里输入文字");
    });
    // 多行文本框：回车可以换行
    item(ui, "多行文本框", |ui| {
        ui.textarea(&mut g.note).placeholder("回车换行");
    });
    // 选择框：从下拉列表里选一项
    item(ui, "选择框", |ui| {
        let fruits = [(0, "苹果"), (1, "香蕉"), (2, "橙子")];
        ui.select(&mut g.fruit, &fruits).w(160);
    });
    // 组合框：输入关键字过滤选项
    item(ui, "组合框", |ui| {
        let cities = [
            ("bj", "北京"),
            ("sh", "上海"),
            ("gz", "广州"),
            ("sz", "深圳"),
            ("hz", "杭州"),
        ];
        ui.combobox(&mut g.city, &cities).placeholder("选择城市").w(200);
    });
    // 日期选择器：点开日历选一天
    item(ui, "日期选择器", |ui| {
        ui.date_picker(&mut g.due).placeholder("选择日期");
    });
    // 日历：直接显示可点选的日历
    item(ui, "日历", |ui| {
        ui.calendar(&mut g.day);
    });
    // 标签页：组件自身的选中页，与顶层分类导航互不影响
    item(ui, "标签页", |ui| {
        let tabs = [(0, "概览"), (1, "详情"), (2, "设置")];
        ui.tabs(&mut g.inner_tab, &tabs);
    });
    // 侧栏项：导航列表里的选中项
    item(ui, "侧栏项", |ui| {
        ui.column().w(220).p(8).gap(2).bordered().rounded_md().children(|ui| {
            ui.sidebar_item(&mut g.page, 0, "收件箱").icon(IconName::Mail);
            ui.sidebar_item(&mut g.page, 1, "归档").icon(IconName::Folder);
            ui.sidebar_item(&mut g.page, 2, "设置").icon(IconName::Settings);
        });
    });
    // 折叠面板：点标题展开或收起内容
    item(ui, "折叠面板", |ui| {
        ui.collapsible("高级选项").default_open(true).children(|ui| {
            ui.text("展开后才构造内容。").text_sm().muted();
        });
    });
    // 手风琴：多个小节里同时只展开一个
    item(ui, "手风琴", |ui| {
        ui.column().w(320).children(|ui| {
            ui.accordion().default_open(0).children(|a| {
                a.item("免费吗？").children(|ui| {
                    ui.text("是的，基于 Apache 2.0 许可。").text_sm().muted();
                });
                a.item("需要显卡吗？").children(|ui| {
                    ui.text("不需要，全部在 CPU 上绘制。").text_sm().muted();
                });
            });
        });
    });
}

// 表单：字段与表单两个组件
fn forms(ui: &mut Ui<'_>, g: &mut Gallery) {
    // 字段：在控件上方放一个标签
    item(ui, "字段", |ui| {
        ui.field("姓名").children(|ui| {
            ui.text_input(&mut g.full_name).placeholder("张三");
        });
    });
    // 表单：多个字段按统一宽度对齐
    item(ui, "表单", |ui| {
        ui.form().children(|ui| {
            ui.field("姓名").children(|ui| {
                ui.text_input(&mut g.form_name).placeholder("李四");
            });
            ui.field("人数").children(|ui| {
                ui.number_input(&mut g.form_seats, 1..=99).w(120);
            });
        });
    });
}

// 数据：列表、表格、树
fn data(ui: &mut Ui<'_>, g: &mut Gallery) {
    // 列表：虚拟滚动，只构造可见的行
    item(ui, "列表", |ui| {
        ui.list(1000).row_height(24).h(120).bordered().rounded_md().show(|ui, i| {
            ui.row().px(10).h_fill().children(|ui| {
                ui.text(format_args!("第 {i} 行，共 1000 行")).text_sm();
            });
        });
    });
    // 表格：多列数据，列宽与内容都可交互
    item(ui, "表格", |ui| {
        let columns = [
            TableColumn::new("文件"),
            TableColumn::new("类型"),
            TableColumn::new("大小").w(84),
        ];
        ui.table(&columns, 12).h(130).show(|row, i| {
            row.text(format_args!("report-{i:02}.pdf"));
            row.text("PDF").muted();
            row.text(format_args!("{} KB", 120 + i * 7)).mono();
        });
    });
    // 树：节点可以展开收起
    item(ui, "树", |ui| {
        ui.tree(&mut g.folder).children(|tree| {
            tree.item(1, "src").icon(IconName::Folder).default_open(true).children(|tree| {
                tree.item(2, "main.rs").icon(IconName::File).show();
                tree.item(3, "ui").icon(IconName::Folder).children(|tree| {
                    tree.item(4, "button.rs").icon(IconName::File).show();
                });
            });
            tree.item(5, "Cargo.toml").icon(IconName::File).show();
        });
    });
}

// 弹出层与菜单：10 个组件，多数由按钮点击触发
fn popups(ui: &mut Ui<'_>) {
    // 弹出框：绑定在触发按钮上，点外面或按 Esc 关闭
    item(ui, "弹出框", |ui| {
        let trigger = ui.button("打开弹出框").outline().response();
        ui.popover(&trigger).children(|ui| {
            ui.text("这是一个弹出框").font_bold();
        });
    });
    // 对话框：按钮打开，内部按钮关闭
    item(ui, "对话框", |ui| {
        if ui.button("打开对话框").outline().clicked() {
            ui.open_dialog("demo-dialog");
        }
        ui.dialog("demo-dialog").title("对话框").children(|ui| {
            ui.text("对话框内容");
            if ui.button("关闭").primary().clicked() {
                ui.close_dialog("demo-dialog");
            }
        });
    });
    // 侧边面板：从窗口边缘滑出的面板
    item(ui, "侧边面板", |ui| {
        if ui.button("打开侧边面板").outline().clicked() {
            ui.open_dialog("demo-sheet");
        }
        ui.sheet("demo-sheet").title("侧边面板").children(|ui| {
            ui.text("面板内容");
            if ui.button("关闭").clicked() {
                ui.close_dialog("demo-sheet");
            }
        });
    });
    // 抽屉：从边缘拉出的抽屉
    item(ui, "抽屉", |ui| {
        if ui.button("打开抽屉").outline().clicked() {
            ui.open_dialog("demo-drawer");
        }
        ui.drawer("demo-drawer").title("抽屉").children(|ui| {
            ui.text("抽屉内容");
            if ui.button("关闭").clicked() {
                ui.close_dialog("demo-drawer");
            }
        });
    });
    // 警告对话框：破坏性操作前的确认
    item(ui, "警告对话框", |ui| {
        if ui.button("删除").danger().clicked() {
            ui.open_dialog("demo-alert");
        }
        ui.alert_dialog("demo-alert", "确定删除吗？")
            .description("此操作无法撤销。")
            .cancel("取消")
            .confirm("删除")
            .danger();
    });
    // 下拉菜单：从按钮展开的菜单
    item(ui, "下拉菜单", |ui| {
        let trigger = ui.button("选项").outline().response();
        ui.dropdown_menu(&trigger).children(|ui| {
            ui.menu_item("复制").shortcut(Shortcut::command('c'));
            ui.menu_separator();
            ui.menu_item("删除").danger();
        });
    });
    // 右键菜单：在按钮上右键打开
    item(ui, "右键菜单", |ui| {
        let target = ui.button("在这里右键").outline().response();
        ui.context_menu(&target).children(|ui| {
            ui.menu_item("复制").shortcut(Shortcut::command('c'));
            ui.menu_item("粘贴").shortcut(Shortcut::command('v'));
        });
    });
    // 菜单栏：顶部菜单，点开后有菜单项
    item(ui, "菜单栏", |ui| {
        ui.menu_bar().children(|ui| {
            ui.menu("文件").children(|ui| {
                ui.menu_item("新建").shortcut(Shortcut::command('n'));
                ui.menu_item("打开").shortcut(Shortcut::command('o'));
            });
            ui.menu("编辑").children(|ui| {
                ui.menu_item("撤销").shortcut(Shortcut::command('z'));
            });
        });
    });
    // 提示消息：点击后弹出会自动消失的提示
    item(ui, "提示消息", |ui| {
        if ui.button("显示提示").outline().clicked() {
            ui.toast("已保存").success();
        }
    });
    // 提示文字：指针停在触发按钮上时显示的说明卡
    item(ui, "提示文字", |ui| {
        let trigger = ui.button("@cpui").link().response();
        ui.hover_card(&trigger).w(220).children(|ui| {
            ui.text("在 CPU 上绘制的原生界面").text_sm();
        });
    });
}

// 布局：13 个组件，通过容器样式展示排列方式
fn layout(ui: &mut Ui<'_>, g: &mut Gallery) {
    // 横排：子项按水平方向排列
    item(ui, "横排", |ui| {
        ui.row().gap(8).children(|ui| {
            ui.button("取消");
            ui.button("保存").primary();
        });
    });
    // 竖排：子项按垂直方向排列
    item(ui, "竖排", |ui| {
        ui.column().gap(4).children(|ui| {
            ui.text("文档").font_bold();
            ui.text("128 项").text_sm().muted();
        });
    });
    // 换行排列：一行放满后自动换到下一行
    item(ui, "换行排列", |ui| {
        ui.flow().gap(6).children(|ui| {
            for n in 1..=10 {
                ui.badge(format_args!("标签 {n}"));
            }
        });
    });
    // 网格：按最小列宽自动分列
    item(ui, "网格", |ui| {
        ui.grid(100).gap(8).children(|ui| {
            for name in ["网络", "显示", "声音", "电池"] {
                ui.button(name).outline().w_fill();
            }
        });
    });
    // 叠放：多个子项叠在同一区域，各自对齐
    item(ui, "叠放", |ui| {
        ui.stack().children(|ui| {
            ui.row().size(36, 36).center().bg_muted().rounded_full().children(|ui| {
                ui.icon(IconName::User);
            });
            ui.row()
                .size(10, 10)
                .bg(Color::hex(0x16a34a))
                .border(2, Color::hex(0xffffff))
                .rounded_full()
                .self_end()
                .justify_self_end();
        });
    });
    // 可用宽度：根据容器宽度选择横排或竖排
    item(ui, "可用宽度", |ui| {
        let wide = ui.available_width() >= 300.0;
        let panel = if wide { ui.row() } else { ui.column() };
        panel.w_fill().gap(8).children(|ui| {
            ui.text_input(&mut g.query).icon(IconName::Search);
            ui.button("搜索").primary();
        });
    });
    // 容器：用自定义样式构造一个盒子
    item(ui, "容器", |ui| {
        let t = ui.theme();
        let style = Style::column()
            .w_fill()
            .p(12)
            .gap(4)
            .rounded(10)
            .border(1, t.accent)
            .bg(t.surface);
        ui.container(style).children(|ui| {
            ui.text("自定义样式的容器").font_bold();
        });
    });
    // 卡片：带边框和内边距的分组
    item(ui, "卡片", |ui| {
        ui.card().children(|ui| {
            ui.heading("卡片");
            ui.text("卡片内容").text_sm().muted();
        });
    });
    // 分栏：拖动中间分隔条调整两侧宽度
    item(ui, "分栏", |ui| {
        ui.column().h(96).bordered().rounded_md().children(|ui| {
            ui.resizable(&mut g.sidebar)
                .min(80)
                .max(280)
                .first(|ui| {
                    ui.column().p(10).children(|ui| {
                        ui.text("侧栏");
                    });
                })
                .second(|ui| {
                    ui.column().p(10).children(|ui| {
                        ui.text("主区域");
                    });
                });
        });
    });
    // 滚动区域：内容超出时滚动
    item(ui, "滚动区域", |ui| {
        ui.scroll().flex_row().w_fill().gap(8).py(4).children(|ui| {
            for i in 0..8 {
                ui.button(format_args!("项 {i}")).small();
            }
        });
    });
    // 浮层：不占布局空间，显示在触发按钮下方
    item(ui, "浮层", |ui| {
        let trigger = ui.button("显示浮层").outline().response();
        if trigger.clicked() {
            g.overlay = !g.overlay;
        }
        let shown = ui.animate("overlay", if g.overlay { 1.0 } else { 0.0 });
        if shown > 0.0 {
            ui.overlay(Place::Below(trigger.rect()))
                .p(10)
                .bg_surface()
                .bordered()
                .rounded_md()
                .opacity(shown)
                .children(|ui| {
                    ui.text("浮层不占布局空间").text_sm();
                });
        }
    });
    // 分隔线：把上下内容分开
    item(ui, "分隔线", |ui| {
        ui.column().w_fill().gap(6).children(|ui| {
            ui.text("上方").text_sm();
            ui.separator();
            ui.text("下方").text_sm();
        });
    });
    // 空白：占满剩余空间，把后面的按钮推到末尾
    item(ui, "空白", |ui| {
        ui.row().w_fill().children(|ui| {
            ui.text("已选 3 项").muted();
            ui.spacer();
            ui.button("清除").small();
        });
    });
}

// 自绘：画布与自定义绘制区域
fn custom(ui: &mut Ui<'_>) {
    // 画布：用 Painter 在回调里画一组柱状图
    item(ui, "画布", |ui| {
        ui.canvas(360, 56).paint(|p| {
            let (w, h) = p.size();
            let accent = p.theme().accent;
            let values = [0.35, 0.62, 0.48, 0.9, 0.55, 0.72];
            let gap = 8.0;
            let bar = (w + gap) / values.len() as f32 - gap;
            for (i, v) in values.iter().enumerate() {
                let rect = Rect::new(i as f32 * (bar + gap), h - v * h, bar, v * h);
                p.rounded(rect, 4.0, accent);
            }
        });
    });
    // 自定义绘制：只声明区域，真正绘制在 App::paint 里完成
    item(ui, "自定义绘制", |ui| {
        ui.custom_area(CUSTOM_TAG, 360, 24);
    });
}

impl App for Gallery {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        // 用 cpui 自带的 Tabs 组件做七类导航，点标签会写回 self.tab
        ui.tabs(
            &mut self.tab,
            &[
                (0, "文字与展示"),
                (1, "输入与控件"),
                (2, "表单"),
                (3, "数据"),
                (4, "弹出层与菜单"),
                (5, "布局"),
                (6, "自绘"),
            ],
        )
        .line();
        // 一条分隔线把导航和内容区隔开
        ui.separator();
        // 内容区可滚动，方便查看较高的组件
        ui.scroll().fill().children(|ui| {
            // 留内边距并按固定间距排列每个组件
            ui.column().w_fill().p(18).gap(12).children(|ui| {
                // 先取出选中的分类，再按分类渲染
                let tab = self.tab;
                match tab {
                    // 文字与展示：11 个组件
                    0 => texts(ui, self),
                    // 输入与控件：20 个组件
                    1 => inputs(ui, self),
                    // 表单：2 个组件
                    2 => forms(ui, self),
                    // 数据：3 个组件
                    3 => data(ui, self),
                    // 弹出层与菜单：10 个组件
                    4 => popups(ui),
                    // 布局：13 个组件
                    5 => layout(ui, self),
                    // 自绘：2 个组件
                    6 => custom(ui),
                    // 兜底分支：理论上不会发生
                    _ => {}
                }
            });
        });
    }

    fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) {
        // 只处理自定义绘制区域约定的标签
        if tag != CUSTOM_TAG {
            return;
        }
        // 用一个固定颜色画出两排小圆点
        let color = Color::hex(0x2563eb);
        // 上排
        for row in 0..2 {
            // 横向依次排列
            for col in 0..20 {
                // 每个点是一个 8×8 的方块，圆角半径取一半即为圆
                let cell = Rect::new(rect.x + col as f32 * 16.0, rect.y + row as f32 * 12.0, 8.0, 8.0);
                // 在自定义区域里绘制
                frame.rounded(cell, 4.0, color);
            }
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    // 设置窗口标题、初始尺寸和中文语言环境
    let options = Options::new("CPUI 组件一览")
        .size(1080, 760)
        .min_size(640, 420)
        .locale(Locale::zh_cn());
    // 启动应用并把控制权交给 cpui 的事件循环
    cpui::run(options, Gallery::default())
}
