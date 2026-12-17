# Agent Note: 枚举属性表（enum-attr）驱动瓦片、情绪与劳工元数据

Status: implemented

## Problem

《矮人要塞》大量系统要按“枚举值”查询附带语义：瓦片类型需要显示名、形状、材质、变体、特殊标记与方向（`df.d_basics.xml:6146-6155`）；情绪类型需要配色与强度系数（`df.d_basics.xml:685-693`）；劳工类型需要显示名与分类（`df.d_basics.xml:11147-11149`）；杠杆目标字符需要映射到建筑类型（`df.game_v.xml:94-96`）；引用类型需要映射到联合成员名（`df.reference.xml:2-4`）。若在模拟或界面代码里用 switch/if 查表，每新增一个枚举项都要改多处代码，数据与逻辑耦合，且外部工具（Lua、DFHack 界面、调试器）无法直接获得这些元数据。

## Decision

XML 元语言为枚举提供一等公民的属性表机制，并由 `Enum.pm` 生成 C++ 查表：

- **声明属性**：`<enum-type>` 内用 `<enum-attr name='...' [type-name='...'] [default-value='...'] [use-key-name='true'] [is-list='true']/>` 声明属性（`SYNTAX.rst:100-134`）。未写 `type-name` 时属性类型为 `const char*`（`Enum.pm:135-139`）；`use-key-name='true'` 时默认值取枚举项名；`is-list='true'` 时生成 `enum_list_attr<T>{count, ptr}`（`Enum.pm:143-148`）。
- **逐项赋值**：成员内用 `<item-attr name='attr' value='...'/>` 覆盖默认值（`Enum.pm:254-278`）；枚举项可带 `original-name`、`comment`、`since`。
- **生成结构**：`Enum.pm:77-185` 生成 `traits<Enum>`：`first_item_value/last_item_value/is_valid(value)`、`key_table[count]`、`attr_table[count+1]`、`attrs(value)`；值越界时 `attrs(value)` 返回最后一行默认行（`Enum.pm:290-292`）。`Enum.pm:189-317` 生成 `key_table`、`attr_table`、`ComplexData`（显式/非连续值时）与 `identity_<traits>::identity`。
- **实例**：`tiletype`（697 项）声明 `caption/shape/material/variant/special/direction`（`df.d_basics.xml:6149-6154`），典型项如 `RampTop`（`caption='ramp top', shape='RAMP_TOP', material='AIR'`，`df.d_basics.xml:6161-6165`）；`emotion_type`（170 项）声明 `color`（默认 7）与 `divider`（默认 0），如 `ACCEPTANCE divider=-8`、`AGITATION divider=4`（`df.d_basics.xml:685-729`）；`unit_labor`（95 项）声明 `caption/category`（`df.d_basics.xml:11147-11149`）；`lever_target_type` 用 `use-key-name='true'` 把每个枚举键名设为 `building_type` 默认值（`df.game_v.xml:94-96`）；`dfhack_room_quality_level` 用 `min_value` 与 四种房型名称为房间品质分级（`df.dfhack.xml:23-100`）。
- **规模**：全仓共 94 处 `<enum-attr>` 声明、14,435 个 `<enum-item>`（`grep` 计数）。

## Alternatives considered

- **在 C++/Lua 代码中手写 switch/映射表** — 最强论据是编译期可优化、无需生成附加表，且复杂逻辑可自由表达。但新增枚举项需同步改多处、外部工具拿不到元数据、数据与逻辑分离失败；属性表把“纯数据映射”统一生成，复杂行为才留给代码，故采用属性表。
- **把属性做成独立 XML 配置文件（按枚举名索引）** — 最强论据是枚举定义与显示/参数解耦，可由 Mod 覆盖。但会导致枚举项与属性值可能不同步、校验分散；DF 选择把属性直接挂在枚举项上，一处定义、生成器校验（`Enum.pm:117-126,254-259` 对未命名/未知/无值属性 `die`）。
- **运行时按字符串名称查表** — 最强论据是灵活、可脚本化。但每次访问都要字符串比较/哈希，模拟热路径（每格 tiletype、每情绪事件）开销不可接受，故生成静态数组 + 整数索引。

## Consequences

- **收益**：新增瓦片/情绪/劳工/建筑只改 XML 数据；`key_table` + `attr_table` 让 C++、Lua 与外部 GUI 共用同一份元数据；越界访问有默认行兜底；`ComplexData` 兼容非连续/显式枚举值。
- **代价与已知上限**：每个带属性的枚举都有 `count+1` 行表，增大二进制体积；字符串/枚举/列表混合属性的类型由 `enum-attr` 推断，类型错误或重复属性会在 codegen 阶段 `die`（`Enum.pm:117-126`）；列表属性的静态数组成员由 `_list_items_<id>` 单独生成，若大量枚举项带大列表会膨胀（`Enum.pm:268-277`）。当枚举非常动态（运行时增项）时需重审此方案。

## Verification

可核对：`Enum.pm:101-152`（属性解析）、`Enum.pm:189-317`（表生成）、`df.d_basics.xml:6146-6155,685-693,11147-11149`、`df.game_v.xml:94-96`；规模由 `grep -h '<enum-attr' df.*.xml | wc -l`（94）与 `grep -h '<enum-item' | wc -l`（14,435）确认。本次未运行 codegen 检查生成表内容。
