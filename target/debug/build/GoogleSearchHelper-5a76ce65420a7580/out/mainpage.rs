# [allow (non_snake_case , non_camel_case_types)] # [allow (unused_braces , unused_parens)] # [allow (clippy :: all)] mod slint_generatedApp {
     use slint :: private_unstable_api :: re_exports as sp ;
     # [allow (unused_imports)] use sp :: {
         RepeatedItemTree as _ , ModelExt as _ , Model as _ , Float as _ }
     ;
     # [derive (Default , PartialEq , Debug , Clone)] pub struct r#TextStyle {
         pub r#font_size : f32 , pub r#font_weight : i32 }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] struct InnerColorSchemeSelector_128 {
         r#color_scheme : sp :: Property < sp :: r#ColorScheme > , globals : sp :: OnceCell < sp :: Weak < SharedGlobals >> , }
     impl InnerColorSchemeSelector_128 {
         fn new () -> :: core :: pin :: Pin < sp :: Rc < Self >> {
             sp :: Rc :: pin (Self :: default ()) }
         fn init (self : :: core :: pin :: Pin < sp :: Rc < Self >> , globals : & sp :: Rc < SharedGlobals >) {
             # ! [allow (unused)] self . globals . set (sp :: Rc :: downgrade (globals)) ;
             let self_rc = self ;
             let _self = self_rc . as_ref () ;
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerColorSchemeSelector_128 :: FIELD_OFFSETS . r#color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . upgrade () . unwrap () . window_adapter_impl ()) . window ()) . color_scheme ()) as _ }
                ) ;
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] struct InnerFluentPalette_129 {
         r#accent_control_border : sp :: Property < slint :: Brush > , r#background : sp :: Property < slint :: Brush > , r#color_scheme : sp :: Property < sp :: r#ColorScheme > , r#control_border : sp :: Property < slint :: Brush > , r#dark_color_scheme : sp :: Property < bool > , globals : sp :: OnceCell < sp :: Weak < SharedGlobals >> , }
     impl InnerFluentPalette_129 {
         fn new () -> :: core :: pin :: Pin < sp :: Rc < Self >> {
             sp :: Rc :: pin (Self :: default ()) }
         fn init (self : :: core :: pin :: Pin < sp :: Rc < Self >> , globals : & sp :: Rc < SharedGlobals >) {
             # ! [allow (unused)] self . globals . set (sp :: Rc :: downgrade (globals)) ;
             let self_rc = self ;
             let _self = self_rc . as_ref () ;
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#accent_control_border }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (if {
                         * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme }
                     . apply_pin (_self) . get () {
                         (slint :: Brush :: LinearGradient (sp :: LinearGradientBrush :: new (180f64 as _ , [sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (352321535f64 as u32) , position : 0.9067000000000001f64 as _ }
                         , sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (603979776f64 as u32) , position : 1f64 as _ }
                        ]))) as _ }
                     else {
                         slint :: Brush :: LinearGradient (sp :: LinearGradientBrush :: new (180f64 as _ , [sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (352321535f64 as u32) , position : 0.9067000000000001f64 as _ }
                         , sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (1711276032f64 as u32) , position : 1f64 as _ }
                        ])) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#background }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (slint :: Brush :: SolidColor (if {
                         * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme }
                     . apply_pin (_self) . get () {
                         (sp :: Color :: from_argb_encoded (4280032284f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294638330f64 as u32) }
                    )) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (InnerColorSchemeSelector_128 :: FIELD_OFFSETS . r#color_scheme . apply_pin (_self . globals . get () . unwrap () . upgrade () . unwrap () . global_ColorSchemeSelector_128 . as_ref ()) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#control_border }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (if {
                         * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme }
                     . apply_pin (_self) . get () {
                         (slint :: Brush :: LinearGradient (sp :: LinearGradientBrush :: new (180f64 as _ , [sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (402653183f64 as u32) , position : 0f64 as _ }
                         , sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (301989888f64 as u32) , position : 0.0833f64 as _ }
                        ]))) as _ }
                     else {
                         slint :: Brush :: LinearGradient (sp :: LinearGradientBrush :: new (180f64 as _ , [sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (251658240f64 as u32) , position : 0.9058f64 as _ }
                         , sp :: GradientStop {
                             color : sp :: Color :: from_argb_encoded (687865856f64 as u32) , position : 1f64 as _ }
                        ])) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     ({
                         let r#returned_expression9 = {
                             let r#tmp_FluentPalette_129_color_scheme = {
                                 * & InnerFluentPalette_129 :: FIELD_OFFSETS . r#color_scheme }
                             . apply_pin (_self) . get () ;
                             ;
                             {
                                 let r#return_check_merge13 = if ! ((r#tmp_FluentPalette_129_color_scheme . clone ()) == (sp :: r#ColorScheme :: r#Unknown)) {
                                     ((true , false ,)) as _ }
                                 else {
                                     (false , {
                                         ((sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . upgrade () . unwrap () . window_adapter_impl ()) . window ()) . color_scheme ()) == (sp :: r#ColorScheme :: r#Dark)) }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge13 . clone ()) . 0 {
                                     ((false , {
                                         ((r#tmp_FluentPalette_129_color_scheme . clone ()) == (sp :: r#ColorScheme :: r#Dark)) }
                                     ,)) as _ }
                                 else {
                                     (false , (r#return_check_merge13 . clone ()) . 1 ,) }
                                 }
                             }
                         ;
                         ;
                         if (r#returned_expression9 . clone ()) . 0 {
                             (false) as _ }
                         else {
                             (r#returned_expression9 . clone ()) . 1 }
                         }
                    ) as _ }
                ) ;
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerVerticalBox_root_41 {
         r#root_41 : sp :: r#Empty , r#root_41_height : sp :: Property < sp :: LogicalLength > , r#root_41_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_41_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_41_width : sp :: Property < sp :: LogicalLength > , r#root_41_y : sp :: Property < sp :: LogicalLength > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerVerticalBox_root_41 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerVerticalBox_root_41 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& []) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 8f64 as _ ;
                         the_struct . r#end = 8f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& []) as _ , 8f64 as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 8f64 as _ ;
                         the_struct . r#end = 8f64 as _ ;
                         the_struct }
                     as _ , sp :: r#LayoutAlignment :: r#Stretch as _)) as _ }
                ) ;
                 }
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => ({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_h }
                ) . apply_pin (_self) . get () , sp :: Orientation :: Vertical => ({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_v }
                ) . apply_pin (_self) . get () , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerSideBar_root_42 {
         r#root_42 : sp :: r#Empty , r#rectangle_43 : sp :: r#Rectangle , r#fs_44 : sp :: r#FocusScope , r#label_46 : sp :: r#SimpleText , r#navigation_47 : sp :: r#Empty , r#empty_55 : sp :: r#Empty , r#bottom_56 : InnerVerticalBox_root_41 , r#root_42_accessible_delegate_focus : sp :: Property < i32 > , r#root_42_current_focused : sp :: Property < i32 > , r#root_42_current_item : sp :: Property < i32 > , r#root_42_empty_45_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_42_empty_45_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_42_empty_45_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_42_empty_55_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_42_empty_55_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_42_empty_55_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_42_fs_44_focused_tab : sp :: Property < i32 > , r#root_42_height : sp :: Property < sp :: LogicalLength > , r#root_42_model : sp :: Property < sp :: ModelRc < sp :: SharedString > > , r#root_42_navigation_47_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_42_navigation_47_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_42_navigation_47_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_42_x : sp :: Property < sp :: LogicalLength > , repeater0 : sp :: Repeater < InnerComponent_rectangle_48 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerSideBar_root_42 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerSideBar_root_42 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_model }
                    ) . apply_pin (_self) . get ()) as _ }
                 }
            ) ;
             InnerVerticalBox_root_41 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#bottom_56 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 7u32 - 1 , tree_index_of_first_child + 8u32 - 1) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_accessible_delegate_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_42_current_focused = ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_focused }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_42_current_focused . clone () as f32) >= ((0f64 as i32) as f32)) {
                             (r#tmp_root_42_current_focused . clone ()) as _ }
                         else {
                             ({
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item }
                            ) . apply_pin (_self) . get () }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_focused }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get () {
                         (({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
                        ) . apply_pin (_self) . get ()) as _ }
                     else {
                         (- 1f64 as i32) }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item }
            ) . apply_pin (_self) . set ({
                 ((0f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Start as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                            ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = ({
                                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layoutinfo_v }
                                ) . apply_pin (_self) . get () ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = (r#layout_info . clone ()) . r#min as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = 0f64 as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 8f64 as _ ;
                             the_struct . r#end = 8f64 as _ ;
                             the_struct }
                         as _ , r#size : ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
                        ) . apply_pin (_self) . get () . get () as _ , r#spacing : 8f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                        ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layoutinfo_h }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layoutinfo_h }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = ({
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layoutinfo_v }
                            ) . apply_pin (_self) . get () ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = (r#layout_info . clone ()) . r#min as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = 0f64 as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layoutinfo_v }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ]) as _ , 8f64 as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 8f64 as _ ;
                         the_struct . r#end = 8f64 as _ ;
                         the_struct }
                     as _ , sp :: r#LayoutAlignment :: r#Start as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
                             + {
                                 * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : ({
                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                        ) . apply_pin (_self) . get () [5usize] as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = ({
                             InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
                         + {
                             * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_h }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = ({
                             InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
                         + {
                             * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_layoutinfo_v }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ]) as _ , 0f64 as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _ , sp :: r#LayoutAlignment :: r#Stretch as _)) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
            ) . apply_pin (_self) . set ({
                 ((0f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_model }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (sp :: VecModel :: < sp :: SharedString > :: from (sp :: vec ! []))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 1usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                         sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Start as _ , r#cells : r#cells . clone () as _ , r#padding : {
                                 let mut the_struct = sp :: Padding :: default () ;
                                 the_struct . r#begin = 0f64 as _ ;
                                 the_struct . r#end = 0f64 as _ ;
                                 the_struct }
                             as _ , r#size : ({
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                            ) . apply_pin (_self) . get () [3usize] as _ , r#spacing : 0f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info_ortho (r#cells . clone () as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info (r#cells . clone () as _ , 0f64 as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , sp :: r#LayoutAlignment :: r#Start as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#rectangle_43 }
                 + sp :: r#Rectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (InnerFluentPalette_129 :: FIELD_OFFSETS . r#background . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () . darker (0.2f64 as f32)) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression0 = {
                                 let r#return_check_merge2 = if ! (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\n"))) {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         ({
                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item }
                                        ) . apply_pin (_self) . set (({
                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_focused }
                                        ) . apply_pin (_self) . get () as _) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge2 . clone ()) . 0 {
                                     ({
                                         let r#return_check_merge1 = if ! (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\u{f700}"))) {
                                             ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                         else {
                                             (false , {
                                                 ({
                                                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
                                                ) . apply_pin (_self) . set (((((({
                                                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
                                                ) . apply_pin (_self) . get () as f64) - (1f64 as f64)) as f32) . max ((0f64 as f32)) as i32) as _) ;
                                                 sp :: r#EventResult :: r#Accept }
                                             ,) }
                                         ;
                                         ;
                                         if (r#return_check_merge1 . clone ()) . 0 {
                                             ({
                                                 let r#return_check_merge0 = if ! (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\u{f701}"))) {
                                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                                 else {
                                                     (false , {
                                                         ({
                                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
                                                        ) . apply_pin (_self) . set (((((({
                                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_fs_44_focused_tab }
                                                        ) . apply_pin (_self) . get () as f64) + (1f64 as f64)) as f32) . min ((((match & ({
                                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_model }
                                                        ) . apply_pin (_self) . get () {
                                                             x => {
                                                                 x . model_tracker () . track_row_count_changes () ;
                                                                 x . row_count () as i32 }
                                                             }
                                                         as f64) - (1f64 as f64)) as f32)) as i32) as _) ;
                                                         sp :: r#EventResult :: r#Accept }
                                                     ,) }
                                                 ;
                                                 ;
                                                 if (r#return_check_merge0 . clone ()) . 0 {
                                                     ((false , {
                                                         sp :: r#EventResult :: r#Reject }
                                                     ,)) as _ }
                                                 else {
                                                     (false , (r#return_check_merge0 . clone ()) . 1 ,) }
                                                 }
                                            ) as _ }
                                         else {
                                             (false , (r#return_check_merge1 . clone ()) . 1 ,) }
                                         }
                                    ) as _ }
                                 else {
                                     (false , (r#return_check_merge2 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression0 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression0 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_released) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression1 = {
                                 let r#return_check_merge3 = if ! (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from (" "))) {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         ({
                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item }
                                        ) . apply_pin (_self) . set (({
                                             * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_focused }
                                        ) . apply_pin (_self) . get () as _) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge3 . clone ()) . 0 {
                                     ((false , {
                                         sp :: r#EventResult :: r#Reject }
                                     ,)) as _ }
                                 else {
                                     (false , (r#return_check_merge3 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression1 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression1 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (16f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (180f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
                 + {
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
             + {
                 * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (180f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
                 + {
                     * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_y }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layout_cache }
                    ) . apply_pin (_self) . get () [0usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
             + {
                 * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41_width }
            ) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerVerticalBox_root_41 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#bottom_56 }
             . apply_pin (x)) ,) ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_h }
                    ) . apply_pin (_self) . get ())) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 180f64 as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = 180f64 as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => (({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                ) + (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_v }
                ) . apply_pin (_self) . get ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerSideBar_root_42 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_48 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , ({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord ,) , 3u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [3usize] as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord ,) , 4u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [5usize] as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layout_cache }
                ) . apply_pin (_self) . get () [4usize] as sp :: Coord ,) , 5u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_55_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Tab , 2u32 => sp :: r#AccessibleRole :: r#Text , 7u32 => {
                     * & Self :: FIELD_OFFSETS . r#bottom_56 }
                 . apply_pin (_self) . accessible_role (0) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (0u32 , sp :: AccessibleStringProperty :: r#DelegateFocus) => sp :: Some (sp :: format ! ("{}" , (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_accessible_delegate_focus }
                ) . apply_pin (_self) . get ()) as f32)) , (2u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (({
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . get ()) , (7u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#bottom_56 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (7u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#bottom_56 }
                 . apply_pin (_self) . accessibility_action (0 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 7u32 => {
                     * & Self :: FIELD_OFFSETS . r#bottom_56 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_48 {
         r#rectangle_48 : sp :: r#Empty , r#state_opacity_49 : sp :: r#Opacity , r#state_50 : sp :: r#Rectangle , r#lab_51 : sp :: r#Empty , r#label_52 : sp :: r#SimpleText , r#touch_53 : sp :: r#TouchArea , r#model_data : sp :: Property < sp :: SharedString > , r#model_index : sp :: Property < i32 > , r#rectangle_48_height : sp :: Property < sp :: LogicalLength > , r#rectangle_48_lab_51_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#rectangle_48_lab_51_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_48 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerSideBar_root_42 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_48 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [1usize] as usize) + ({
                             * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
                        ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 8f64 as _ ;
                             the_struct . r#end = 8f64 as _ ;
                             the_struct }
                         as _ , r#size : 180f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 8f64 as _ ;
                         the_struct . r#end = 8f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#state_opacity_49 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_rectangle_48_state = if ({
                             * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                             (1f64) as _ }
                         else {
                             if ({
                                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                                 (2f64) as _ }
                             else {
                                 if ((({
                                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
                                ) . apply_pin (_self) . get () as f32) == ((_self . parent . upgrade () . as_ref () . map (| x | (InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () as f32)) {
                                     (3f64) as _ }
                                 else {
                                     if ((({
                                         * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
                                    ) . apply_pin (_self) . get () as f32) == ((_self . parent . upgrade () . as_ref () . map (| x | (InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_focused) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () as f32)) {
                                         (4f64) as _ }
                                     else {
                                         0f64 }
                                     }
                                 }
                             }
                         ;
                         ;
                         if ((r#tmp_rectangle_48_state . clone () as f32) == (1f64 as f32)) {
                             (0.8f64) as _ }
                         else {
                             if ((r#tmp_rectangle_48_state . clone () as f32) == (2f64 as f32)) {
                                 (0.8f64) as _ }
                             else {
                                 if ((r#tmp_rectangle_48_state . clone () as f32) == (3f64 as f32)) {
                                     (1f64) as _ }
                                 else {
                                     if ((r#tmp_rectangle_48_state . clone () as f32) == (4f64 as f32)) {
                                         (0.8f64) as _ }
                                     else {
                                         0f64 }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#state_50 }
                 + sp :: r#Rectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (InnerFluentPalette_129 :: FIELD_OFFSETS . r#background . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ({
                         let r#tmp_lab_51_padding = 8f64 ;
                         ;
                         ((((({
                             * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                        ) . apply_pin (_self) . get () . get () as f64) - (r#tmp_lab_51_padding . clone () as f64)) as f64) - (r#tmp_lab_51_padding . clone () as f64)) }
                     as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_data }
                    ) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             {
                                 let _ = (_self . parent . upgrade () . as_ref () . map (| x | (InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item) . apply_pin (x . as_pin_ref ()))) . map (| x | x . set (({
                                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
                                ) . apply_pin (_self) . get () as _)) ;
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 {
                     }
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => (({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                ) + ({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                )) , sp :: Orientation :: Vertical => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    )) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (({
                             * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#preferred as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . get () as usize }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_navigation_47_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [0usize] as usize) + ({
                         * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
                    ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord ,) , 1u32 => (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , ((((({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as f64) - (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 3u32 => (((1f64 as f64) * (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord , ((1f64 as f64) * (180f64 as f64)) as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 180f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => ({
                     let r#tmp_lab_51_padding = 8f64 ;
                     ;
                     ((((({
                         * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (r#tmp_lab_51_padding . clone () as f64)) as f64) - (r#tmp_lab_51_padding . clone () as f64)) }
                 as sp :: Coord , ({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48_lab_51_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 8f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 5u32 => sp :: r#AccessibleRole :: r#Text , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (5u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (({
                     * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . get ()) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_rectangle_48 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerSideBar_root_42 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerSideBar_root_42 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             6usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 4u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 5u32 , parent_index : 0u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 6u32 , parent_index : 0u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 5u32 , parent_index : 1u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 6u32 , parent_index : 2u32 , item_array_index : 5u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_48 , sp :: ItemVTable , sp :: AllowPin > ;
             6usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#rectangle_48 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#state_opacity_49 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#lab_51 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#touch_53 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#state_50 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#label_52 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_48) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_48 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_48 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_48 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_48 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 6u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_48 {
         type Data = sp :: SharedString ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . set (_index as _) ;
             ({
                 * & InnerComponent_rectangle_48 :: FIELD_OFFSETS . r#model_data }
            ) . apply_pin (_self) . set (_data) ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_48 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerButton_root_57 {
         r#root_57 : sp :: r#Empty , r#i_background_58 : sp :: r#BasicBorderRectangle , r#i_border_59 : sp :: r#BasicBorderRectangle , r#i_touch_area_65 : sp :: r#TouchArea , r#i_focus_scope_66 : sp :: r#FocusScope , r#root_57_checked : sp :: Property < bool > , r#root_57_colorize_icon : sp :: Property < bool > , r#root_57_has_focus : sp :: Property < bool > , r#root_57_height : sp :: Property < sp :: LogicalLength > , r#root_57_i_background_58_width : sp :: Property < sp :: LogicalLength > , r#root_57_i_layout_60_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_57_i_layout_60_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_57_i_layout_60_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_57_icon : sp :: Property < sp :: Image > , r#root_57_state : sp :: Property < i32 > , r#root_57_text_color : sp :: Property < slint :: Brush > , r#root_57_width : sp :: Property < sp :: LogicalLength > , r#root_57_x : sp :: Property < sp :: LogicalLength > , r#root_57_y : sp :: Property < sp :: LogicalLength > , r#root_57_accessible_action_default : sp :: Callback < () , () > , r#root_57_clicked : sp :: Callback < () , () > , repeater0 : sp :: Repeater < InnerComponent_image_61 > , repeater1 : sp :: Repeater < InnerComponent_text_63 > , repeater2 : sp :: Repeater < InnerComponent_rectangle_67 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerButton_root_57 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerButton_root_57 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new ({
                         let r#tmp_root_57_icon = ({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_icon }
                        ) . apply_pin (_self) . get () ;
                         ;
                         (((((r#tmp_root_57_icon . clone () . size ()) . r#width as f32) > ((0f64 as i32) as f32))) && ((((r#tmp_root_57_icon . clone () . size ()) . r#height as f32) > ((0f64 as i32) as f32)))) }
                     as bool)) as _ }
                 }
            ) ;
             _self . repeater1 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (false as bool)) as _ }
                 }
            ) ;
             _self . repeater2 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (((({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_has_focus }
                    ) . apply_pin (_self) . get ()) && (({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ())) as bool)) as _ }
                 }
            ) ;
             sp :: Property :: link_two_way (({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self)) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_accessible_action_default }
                ) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_has_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_background_58_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 2usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater1 . instances_vec () ;
                         r#repeated_indices [1usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [1usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                         sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Center as _ , r#cells : r#cells . clone () as _ , r#padding : {
                                 let mut the_struct = sp :: Padding :: default () ;
                                 the_struct . r#begin = 12f64 as _ ;
                                 the_struct . r#end = 12f64 as _ ;
                                 the_struct }
                             as _ , r#size : ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_background_58_width }
                            ) . apply_pin (_self) . get () . get () as _ , r#spacing : 4f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater1 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info (r#cells . clone () as _ , 4f64 as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 12f64 as _ ;
                             the_struct . r#end = 12f64 as _ ;
                             the_struct }
                         as _ , sp :: r#LayoutAlignment :: r#Center as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater1 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info_ortho (r#cells . clone () as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 5f64 as _ ;
                             the_struct . r#end = 5f64 as _ ;
                             the_struct }
                         as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ! ({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ((({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                         + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()) && (({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get ())) {
                             (2f64) as _ }
                         else {
                             if ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                                 (3f64) as _ }
                             else {
                                 if ({
                                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                ) . apply_pin (_self) . get () {
                                     (4f64) as _ }
                                 else {
                                     0f64 }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_text_color }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_57_state = ({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_57_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2281701375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_57_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (2147483648f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3019898879f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_root_57_state . clone () as f32) == (4f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                    )) as _ }
                                 else {
                                     if ({
                                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                    ) . apply_pin (_self) . get () {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                                        ) }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_57_state = ({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_57_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (704643071f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (939524096f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_57_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (3428896255f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3422576568f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (150994943f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_root_57_state . clone () as f32) == (3f64 as f32)) {
                                     (if ({
                                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                    ) . apply_pin (_self) . get () {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (3865103871f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (3858784184f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (2163866105f64 as u32) }
                                        ) }
                                    ) as _ }
                                 else {
                                     if ((r#tmp_root_57_state . clone () as f32) == (4f64 as f32)) {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                                        )) as _ }
                                     else {
                                         if false {
                                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                                 (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                                             else {
                                                 sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                                            )) as _ }
                                         else {
                                             slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                                 (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                             else {
                                                 sp :: Color :: from_argb_encoded (3019898879f64 as u32) }
                                            ) }
                                         }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_57_state = ({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_57_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32))) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_57_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 if ((r#tmp_root_57_state . clone () as f32) == (4f64 as f32)) {
                                     (InnerFluentPalette_129 :: FIELD_OFFSETS . r#accent_control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get ()) as _ }
                                 else {
                                     if false {
                                         (InnerFluentPalette_129 :: FIELD_OFFSETS . r#accent_control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get ()) as _ }
                                     else {
                                         InnerFluentPalette_129 :: FIELD_OFFSETS . r#control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if false {
                                 ({
                                     ({
                                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                    ) . apply_pin (_self) . set (! ({
                                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                                    ) . apply_pin (_self) . get () as _) }
                                ) ;
                                 }
                             else {
                                 {
                                     }
                                 }
                             ;
                             ({
                                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_clicked }
                            ) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (true) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression2 = {
                                 let r#return_check_merge4 = if ! (((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from (" ")))) || ((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\n"))))) {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         ({
                                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) . call (& ()) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge4 . clone ()) . 0 {
                                     ((false , {
                                         sp :: r#EventResult :: r#Reject }
                                     ,)) as _ }
                                 else {
                                     (false , (r#return_check_merge4 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression2 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression2 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 1u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater1 . visit (order , visitor) }
                 2u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_67 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater2 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_h }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 0f64 as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 0f64 as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 1u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater1 . range ()) }
                 2u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_67 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater2 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_61 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 1u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_63 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater1 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 2u32 => {
                     InnerButton_root_57 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_67 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater2 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Button , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (0u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if false {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (0u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (0u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (0u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: SupportedAccessibilityAction :: r#Default , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_image_61 {
         r#image_61 : sp :: r#ImageItem , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_image_61 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_image_61 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 let _ = (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_icon) . apply_pin (x . as_pin_ref ()))) . map (| x | sp :: Property :: link_two_way (({
                     * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , x)) ;
                 }
             ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_colorize_icon) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () {
                         ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_text_color) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
                     else {
                         slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32)) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set ({
                 (sp :: r#ImageFit :: r#Contain) as sp :: r#ImageFit }
            ) ;
             ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (20f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = sp :: Item :: layout_info (({
                         * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 20f64 as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = 20f64 as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord , 20f64 as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [0usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , 5f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_image_61 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             1usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_image_61 , sp :: ItemVTable , sp :: AllowPin > ;
             1usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_image_61 :: FIELD_OFFSETS . r#image_61 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_image_61) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_image_61 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_image_61 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_image_61 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_image_61 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 6u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_image_61 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_image_61 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_text_63 {
         r#text_63 : sp :: r#SimpleText , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_text_63 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_text_63 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_text_color) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_i_layout_60_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [2usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , 5f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_text_63 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             1usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_text_63 , sp :: ItemVTable , sp :: AllowPin > ;
             1usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_text_63 :: FIELD_OFFSETS . r#text_63 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_text_63) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_text_63 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_text_63 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_text_63 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_text_63 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 7u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_text_63 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_text_63 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_67 {
         r#rectangle_67 : sp :: r#BasicBorderRectangle , r#rectangle_68 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_67 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_67 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_rectangle_67 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_57 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             2usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_67 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_67 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_67 :: FIELD_OFFSETS . r#rectangle_68 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_67) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_67 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_67 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_67 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_67 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 4u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_67 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_67 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerComboBoxBase_root_70 {
         r#root_70 : sp :: r#Empty , r#i_focus_scope_71 : sp :: r#FocusScope , r#i_touch_area_72 : sp :: r#TouchArea , r#root_70_current_index : sp :: Property < i32 > , r#root_70_current_value : sp :: Property < sp :: SharedString > , r#root_70_has_focus : sp :: Property < bool > , r#root_70_height : sp :: Property < sp :: LogicalLength > , r#root_70_model : sp :: Property < sp :: ModelRc < sp :: SharedString > > , r#root_70_width : sp :: Property < sp :: LogicalLength > , r#root_70_selected : sp :: Callback < (sp :: SharedString ,) , () > , r#root_70_show_popup : sp :: Callback < () , () > , change_tracker0 : sp :: ChangeTracker , change_tracker1 : sp :: ChangeTracker , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComboBoxBase_root_70 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComboBoxBase_root_70 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             ({
                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
            ) . apply_pin (_self) . set ({
                 ((0f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (match & ({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                    ) . apply_pin (_self) . get () {
                         x => {
                             let index = (({
                                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                            ) . apply_pin (_self) . get ()) as usize ;
                             x . row_data_tracked (index) . unwrap_or_default () }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_has_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get ()) && (({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (true) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression5 = {
                                 let r#return_check_merge8 = if ! ! ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         sp :: r#EventResult :: r#Reject }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge8 . clone ()) . 0 {
                                     ({
                                         let r#return_check_merge7 = if (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\u{f700}"))) {
                                             ((false , {
                                                 _self . r#fn_move_selection_up () ;
                                                 sp :: r#EventResult :: r#Accept }
                                             ,)) as _ }
                                         else {
                                             if ! (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\u{f701}"))) {
                                                 ({
                                                     if (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\n"))) {
                                                         ({
                                                             ({
                                                                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_show_popup }
                                                            ) . apply_pin (_self) . call (& ()) }
                                                        ) ;
                                                         }
                                                     else {
                                                         {
                                                             }
                                                         }
                                                     ;
                                                     (true , sp :: r#EventResult :: r#Reject ,) }
                                                ) as _ }
                                             else {
                                                 (false , {
                                                     _self . r#fn_move_selection_down () ;
                                                     sp :: r#EventResult :: r#Accept }
                                                 ,) }
                                             }
                                         ;
                                         ;
                                         if (r#return_check_merge7 . clone ()) . 0 {
                                             ((false , {
                                                 sp :: r#EventResult :: r#Reject }
                                             ,)) as _ }
                                         else {
                                             (false , (r#return_check_merge7 . clone ()) . 1 ,) }
                                         }
                                    ) as _ }
                                 else {
                                     (false , (r#return_check_merge8 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression5 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression5 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . set_focus_item (& sp :: ItemRc :: new (sp :: VRcMapped :: origin (& _self . self_weak . get () . unwrap () . upgrade () . unwrap ()) , _self . tree_index_of_first_child . get () + 1u32 - 1) , true) ;
                             ({
                                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_show_popup }
                            ) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#scroll_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression6 = {
                                 let r#return_check_merge10 = if ! (((args . 0 . clone ()) . r#delta_y as f32) < (- 2f64 as f32)) {
                                     ((sp :: r#EventResult :: r#Reject , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , {
                                         _self . r#fn_move_selection_down () ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge10 . clone ()) . 1 {
                                     ({
                                         let r#return_check_merge9 = if ! (((args . 0 . clone ()) . r#delta_y as f32) > (2f64 as f32)) {
                                             ((sp :: r#EventResult :: r#Reject , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                         else {
                                             (sp :: r#EventResult :: r#Reject , false , {
                                                 _self . r#fn_move_selection_up () ;
                                                 sp :: r#EventResult :: r#Accept }
                                             ,) }
                                         ;
                                         ;
                                         if (r#return_check_merge9 . clone ()) . 1 {
                                             (({
                                                 sp :: r#EventResult :: r#Reject }
                                             , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                         else {
                                             (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge9 . clone ()) . 2 ,) }
                                         }
                                    ) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge10 . clone ()) . 2 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression6 . clone ()) . 1 {
                                 ((r#returned_expression6 . clone ()) . 0) as _ }
                             else {
                                 (r#returned_expression6 . clone ()) . 2 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             ({
                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
             # [allow (dead_code , unused)] _self . change_tracker0 . init (self_weak , move | self_weak | {
                 let self_rc = self_weak . upgrade () . unwrap () ;
                 let _self = self_rc . as_pin_ref () ;
                 ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                ) . apply_pin (_self) . get () }
             , move | self_weak , _ | {
                 let self_rc = self_weak . upgrade () . unwrap () ;
                 let _self = self_rc . as_pin_ref () ;
                 {
                     {
                         _self . r#fn_update_current_value () }
                     }
                 ;
                 }
            ) ;
             let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
             # [allow (dead_code , unused)] _self . change_tracker1 . init (self_weak , move | self_weak | {
                 let self_rc = self_weak . upgrade () . unwrap () ;
                 let _self = self_rc . as_pin_ref () ;
                 ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                ) . apply_pin (_self) . get () }
             , move | self_weak , _ | {
                 let self_rc = self_weak . upgrade () . unwrap () ;
                 let _self = self_rc . as_pin_ref () ;
                 {
                     {
                         _self . r#fn_reset_current () }
                     }
                 ;
                 }
            ) ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         # [allow (dead_code , unused)] pub fn r#fn_clear_focus (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . set_focus_item (& sp :: ItemRc :: new (sp :: VRcMapped :: origin (& _self . self_weak . get () . unwrap () . upgrade () . unwrap ()) , _self . tree_index_of_first_child . get () + 1u32 - 1) , false)) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_focus (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . set_focus_item (& sp :: ItemRc :: new (sp :: VRcMapped :: origin (& _self . self_weak . get () . unwrap () . upgrade () . unwrap ()) , _self . tree_index_of_first_child . get () + 1u32 - 1) , true)) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_move_selection_down (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             ({
                 _self . r#fn_select (((((({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                ) . apply_pin (_self) . get () as f64) + (1f64 as f64)) as f32) . min ((((match & ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                ) . apply_pin (_self) . get () {
                     x => {
                         x . model_tracker () . track_row_count_changes () ;
                         x . row_count () as i32 }
                     }
                 as f64) - (1f64 as f64)) as f32)) as i32) as _) }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_move_selection_up (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             ({
                 _self . r#fn_select (((((({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                ) . apply_pin (_self) . get () as f64) - (1f64 as f64)) as f32) . max ((0f64 as f32)) as i32) as _) }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_reset_current (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             ({
                 ({
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                ) . apply_pin (_self) . set ((0f64 as i32) as _) }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_select (self : :: core :: pin :: Pin < & Self > , arg_0 : i32 ,) -> () {
             let _self = self ;
             let args = (arg_0 ,) ;
             ({
                 let r#returned_expression3 = {
                     let r#return_check_merge5 = if ! ! ({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                         ({
                             {
                                 }
                             ;
                             {
                                 }
                             ;
                             (true ,) }
                        ) as _ }
                     else {
                         (false ,) }
                     ;
                     ;
                     if (r#return_check_merge5 . clone ()) . 0 {
                         ({
                             {
                                 ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                                ) . apply_pin (_self) . set (args . 0 . clone () as _) ;
                                 if ((({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                                ) . apply_pin (_self) . get ()) != (match & ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                                ) . apply_pin (_self) . get () {
                                     x => {
                                         let index = (({
                                             * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                                        ) . apply_pin (_self) . get ()) as usize ;
                                         x . row_data_tracked (index) . unwrap_or_default () }
                                     }
                                )) {
                                     ({
                                         _self . r#fn_update_current_value () }
                                    ) ;
                                     }
                                 else {
                                     {
                                         }
                                     }
                                 ;
                                 ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_selected }
                                ) . apply_pin (_self) . call (& (({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                                ) . apply_pin (_self) . get () as _ ,)) }
                             ;
                             {
                                 }
                             ;
                             (true ,) }
                        ) as _ }
                     else {
                         (false ,) }
                     }
                 ;
                 ;
                 if (r#returned_expression3 . clone ()) . 0 {
                     ({
                         }
                    ) ;
                     }
                 else {
                     {
                         }
                     }
                 }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_update_current_value (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             ({
                 let r#returned_expression4 = {
                     let r#return_check_merge6 = if ! ((((({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                    ) . apply_pin (_self) . get () as f32) < ((0f64 as i32) as f32))) || (((({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                    ) . apply_pin (_self) . get () as f32) >= (match & ({
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                    ) . apply_pin (_self) . get () {
                         x => {
                             x . model_tracker () . track_row_count_changes () ;
                             x . row_count () as i32 }
                         }
                     as f32)))) {
                         ({
                             {
                                 }
                             ;
                             {
                                 }
                             ;
                             (true ,) }
                        ) as _ }
                     else {
                         {
                             {
                                 ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                                ) . apply_pin (_self) . set (sp :: SharedString :: from ("") as _) }
                             ;
                             (false ,) }
                         }
                     ;
                     ;
                     if (r#return_check_merge6 . clone ()) . 0 {
                         ({
                             {
                                 ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                                ) . apply_pin (_self) . set (match & ({
                                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                                ) . apply_pin (_self) . get () {
                                     x => {
                                         let index = (({
                                             * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index }
                                        ) . apply_pin (_self) . get ()) as usize ;
                                         x . row_data_tracked (index) . unwrap_or_default () }
                                     }
                                 as _) }
                             ;
                             {
                                 }
                             ;
                             (true ,) }
                        ) as _ }
                     else {
                         (false ,) }
                     }
                 ;
                 ;
                 if (r#returned_expression4 . clone ()) . 0 {
                     ({
                         }
                    ) ;
                     }
                 else {
                     {
                         }
                     }
                 }
            ) ;
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerScrollBar_root_73 {
         r#root_73 : sp :: r#BasicBorderRectangle , r#thumb_74 : sp :: r#BasicBorderRectangle , r#touch_area_75 : sp :: r#TouchArea , r#up_scroll_button_opacity_76 : sp :: r#Opacity , r#up_scroll_button_77 : sp :: r#TouchArea , r#icon_opacity_78 : sp :: r#Opacity , r#icon_79 : sp :: r#ImageItem , r#down_scroll_button_opacity_80 : sp :: r#Opacity , r#down_scroll_button_81 : sp :: r#TouchArea , r#icon_opacity_82 : sp :: r#Opacity , r#icon_83 : sp :: r#ImageItem , r#root_73_down_scroll_button_81_icon : sp :: Property < sp :: Image > , r#root_73_down_scroll_button_81_state : sp :: Property < i32 > , r#root_73_height : sp :: Property < sp :: LogicalLength > , r#root_73_horizontal : sp :: Property < bool > , r#root_73_maximum : sp :: Property < sp :: LogicalLength > , r#root_73_page_size : sp :: Property < sp :: LogicalLength > , r#root_73_size : sp :: Property < sp :: LogicalLength > , r#root_73_state : sp :: Property < i32 > , r#root_73_thumb_74_height : sp :: Property < sp :: LogicalLength > , r#root_73_thumb_74_width : sp :: Property < sp :: LogicalLength > , r#root_73_touch_area_75_pressed_value : sp :: Property < sp :: LogicalLength > , r#root_73_track_size : sp :: Property < sp :: LogicalLength > , r#root_73_up_scroll_button_77_icon : sp :: Property < sp :: Image > , r#root_73_up_scroll_button_77_state : sp :: Property < i32 > , r#root_73_value : sp :: Property < sp :: LogicalLength > , r#root_73_width : sp :: Property < sp :: LogicalLength > , r#root_73_x : sp :: Property < sp :: LogicalLength > , r#root_73_y : sp :: Property < sp :: LogicalLength > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerScrollBar_root_73 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerScrollBar_root_73 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (4281084972f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (4293980400f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32)) }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_down_scroll_button_81_icon }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_0 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_1 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_down_scroll_button_81_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             0f64 }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (6f64) as _ }
                     else {
                         2f64 }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get ()) || (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get ()))) || (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get ())) {
                         (1f64) as _ }
                     else {
                         0f64 }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_size }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         {
                             let r#tmp_root_73_maximum = ({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                            ) . apply_pin (_self) . get () . get () ;
                             ;
                             ((if ((r#tmp_root_73_maximum . clone () as f32) <= (((0f64 as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) as f32)) {
                                 (0f64) as _ }
                             else {
                                 {
                                     let r#tmp_root_73_page_size = ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_page_size }
                                    ) . apply_pin (_self) . get () . get () ;
                                     ;
                                     (((16f64 as sp :: Coord) . max ((((({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                                    ) . apply_pin (_self) . get () . get () as f64) * (((r#tmp_root_73_page_size . clone () as f64) / (((r#tmp_root_73_maximum . clone () as f64) + (r#tmp_root_73_page_size . clone () as f64)) as f64)) as f64)) as sp :: Coord)) as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
                                 }
                             as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
                         }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ! ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_size }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         {
                             let r#tmp_root_73_maximum = ({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                            ) . apply_pin (_self) . get () . get () ;
                             ;
                             ((if ((r#tmp_root_73_maximum . clone () as f32) <= (((0f64 as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) as f32)) {
                                 (0f64) as _ }
                             else {
                                 {
                                     let r#tmp_root_73_page_size = ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_page_size }
                                    ) . apply_pin (_self) . get () . get () ;
                                     ;
                                     (((16f64 as sp :: Coord) . max ((((((({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                                    ) . apply_pin (_self) . get () . get () as f64) * (r#tmp_root_73_page_size . clone () as f64)) as f64) / (((r#tmp_root_73_maximum . clone () as f64) + (r#tmp_root_73_page_size . clone () as f64)) as f64)) as sp :: Coord)) as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
                                 }
                             as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
                         }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (((({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                        ) . apply_pin (_self) . get () . get () as f64) - (32f64 as f64))) as _ }
                     else {
                         ((({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                        ) . apply_pin (_self) . get () . get () as f64) - (32f64 as f64)) }
                     as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_up_scroll_button_77_icon }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_2 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_3 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_up_scroll_button_77_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             0f64 }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                    )) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         ({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                        ) . apply_pin (_self) . get () . get () }
                     as f64) / (2f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#moved) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if ((true) && (({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get ())) {
                                 ({
                                     ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                    ) . apply_pin (_self) . set (sp :: LogicalLength :: new (- (0f64 as sp :: Coord) . max (((({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . min ((((({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_touch_area_75_pressed_value }
                                    ) . apply_pin (_self) . get () . get () as f64) + (if ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                                    ) . apply_pin (_self) . get () {
                                         (((((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_x) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed_x) . apply_pin (_self) . get () . get () as f64)) as f64) * (((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                                        ) . apply_pin (_self) . get () . get () as f64) / (((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                                        ) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                                        ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64))) as _ }
                                     else {
                                         ((((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_y) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed_y) . apply_pin (_self) . get () . get () as f64)) as f64) * (((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                                        ) . apply_pin (_self) . get () . get () as f64) / (((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                                        ) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                                        ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64)) }
                                     as f64)) as sp :: Coord)) as sp :: Coord)) as sp :: Coord) as _) }
                                ) ;
                                 }
                             else {
                                 {
                                     }
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#pointer_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if (((((args . 0 . clone ()) . r#button) == (sp :: r#PointerEventButton :: r#Left))) && ((((args . 0 . clone ()) . r#kind) == (sp :: r#PointerEventKind :: r#Down)))) {
                                 ({
                                     ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_touch_area_75_pressed_value }
                                    ) . apply_pin (_self) . set (sp :: LogicalLength :: new (- ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                    ) . apply_pin (_self) . get () . get () as sp :: Coord) as _) }
                                ) ;
                                 }
                             else {
                                 {
                                     }
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#scroll_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression7 = {
                                 let r#return_check_merge11 = if ((({
                                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                                ) . apply_pin (_self) . get ()) && ((((args . 0 . clone ()) . r#delta_x as f32) != (0f64 as f32)))) {
                                     ((false , {
                                         ({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                        ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                                        ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((0f64 as sp :: Coord) . min ((((({
                                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                        ) . apply_pin (_self) . get () . get () as f64) + ((args . 0 . clone ()) . r#delta_x as f64)) as sp :: Coord)) as sp :: Coord)) as sp :: Coord) as _) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,)) as _ }
                                 else {
                                     if ! ((! ({
                                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                                    ) . apply_pin (_self) . get ()) && ((((args . 0 . clone ()) . r#delta_y as f32) != (0f64 as f32)))) {
                                         ({
                                             {
                                                 }
                                             ;
                                             (true , sp :: r#EventResult :: r#Reject ,) }
                                        ) as _ }
                                     else {
                                         (false , {
                                             ({
                                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                                            ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((0f64 as sp :: Coord) . min ((((({
                                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                                            ) . apply_pin (_self) . get () . get () as f64) + ((args . 0 . clone ()) . r#delta_y as f64)) as sp :: Coord)) as sp :: Coord)) as sp :: Coord) as _) ;
                                             sp :: r#EventResult :: r#Accept }
                                         ,) }
                                     }
                                 ;
                                 ;
                                 if (r#return_check_merge11 . clone ()) . 0 {
                                     (({
                                         sp :: r#EventResult :: r#Reject }
                                     , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge11 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression7 . clone ()) . 1 {
                                 ((r#returned_expression7 . clone ()) . 0) as _ }
                             else {
                                 (r#returned_expression7 . clone ()) . 2 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_opacity_76 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (1f64) as _ }
                     else {
                         0f64 }
                    ) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((0f64 as sp :: Coord) . min ((((({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                            ) . apply_pin (_self) . get () . get () as f64) + (10f64 as f64)) as sp :: Coord)) as sp :: Coord) as _) }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_78 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (1f64) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_up_scroll_button_77_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                        ) }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#image_implicit_size = ({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_up_scroll_button_77_icon }
                        ) . apply_pin (_self) . get () . size () ;
                         ;
                         (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                     as f64) * (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                     + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_2 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_3 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_up_scroll_button_77_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (6f64) as _ }
                     else {
                         8f64 }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_opacity_80 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (1f64) as _ }
                     else {
                         0f64 }
                    ) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                            ) . apply_pin (_self) . get () . get () as sp :: Coord) . max ((((({
                                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                            ) . apply_pin (_self) . get () . get () as f64) - (10f64 as f64)) as sp :: Coord)) as sp :: Coord) as _) }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_82 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (1f64) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_down_scroll_button_81_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                        ) }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#image_implicit_size = ({
                             * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_down_scroll_button_81_icon }
                        ) . apply_pin (_self) . get () . size () ;
                         ;
                         (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                     as f64) * (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                     + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_0 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_1 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_down_scroll_button_81_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (6f64) as _ }
                     else {
                         8f64 }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => (({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                ) + ({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                )) , sp :: Orientation :: Vertical => (({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                ) + ({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                )) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                    ) . apply_pin (_self) . get () . get () as f64))) as _ }
                 else {
                     ((16f64 as f64) + (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                    ) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64) * (((- ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                    ) . apply_pin (_self) . get () . get () as f64) / (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64)) }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                    ) . apply_pin (_self) . get () . get () as f64))) as _ }
                 else {
                     ((16f64 as f64) + (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_track_size }
                    ) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_thumb_74_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64) * (((- ({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
                    ) . apply_pin (_self) . get () . get () as f64) / (({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64)) }
                 as sp :: Coord ,) , 2u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     4f64 }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     4f64 }
                 as sp :: Coord ,) , 4u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     ((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) - (4f64 as f64)) }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     ((((({
                         * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) - (4f64 as f64)) }
                 as sp :: Coord ,) , 5u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 7u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 8u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 9u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 10u32 => (({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerComboBox_root_84 {
         r#root_84 : sp :: r#Empty , r#background_86 : sp :: r#BasicBorderRectangle , r#text_88 : sp :: r#SimpleText , r#icon_89 : sp :: r#ImageItem , r#base_85 : InnerComboBoxBase_root_70 , r#root_84_background_86_width : sp :: Property < sp :: LogicalLength > , r#root_84_height : sp :: Property < sp :: LogicalLength > , r#root_84_layout_87_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_84_layout_87_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_84_layout_87_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_84_state : sp :: Property < i32 > , r#root_84_width : sp :: Property < sp :: LogicalLength > , r#root_84_x : sp :: Property < sp :: LogicalLength > , r#root_84_y : sp :: Property < sp :: LogicalLength > , repeater0 : sp :: Repeater < InnerComponent_rectangle_90 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComboBox_root_84 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComboBox_root_84 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (((({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + {
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_has_focus }
                    ) . apply_pin (_self) . get ()) && (({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + {
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ())) as bool)) as _ }
                 }
            ) ;
             InnerComboBoxBase_root_70 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#base_85 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 1u32 - 1 , tree_index_of_first_child + 4u32 - 1) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_background_86_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = sp :: Item :: layout_info (({
                                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
                                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 12f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 12f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 11f64 as _ ;
                             the_struct . r#end = 11f64 as _ ;
                             the_struct }
                         as _ , r#size : ({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_background_86_width }
                        ) . apply_pin (_self) . get () . get () as _ , r#spacing : 8f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                        ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = sp :: Item :: layout_info (({
                                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 12f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 12f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , 8f64 as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 11f64 as _ ;
                         the_struct . r#end = 11f64 as _ ;
                         the_struct }
                     as _ , sp :: r#LayoutAlignment :: r#Stretch as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ! ({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + {
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                         + {
                             * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             if ({
                                 InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                             + {
                                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                                 (3f64) as _ }
                             else {
                                 0f64 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                 + {
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1f64 as f64) * (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                 + {
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_show_popup }
                ) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             {
                                 let popup_instance = InnerComponent_popup_93 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () ;
                                 let popup_instance_vrc = sp :: VRc :: map (popup_instance . clone () , | x | x) ;
                                 InnerComponent_popup_93 :: user_init (popup_instance_vrc . clone ()) ;
                                 let position = {
                                     let _self = popup_instance_vrc . as_pin_ref () ;
                                     {
                                         let mut the_struct = sp :: Point :: default () ;
                                         the_struct . r#x = ({
                                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_x }
                                        ) . apply_pin (_self) . get () . get () as _ ;
                                         the_struct . r#y = ({
                                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_y }
                                        ) . apply_pin (_self) . get () . get () as _ ;
                                         the_struct }
                                     }
                                 ;
                                 sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . show_popup (& sp :: VRc :: into_dyn (popup_instance . into ()) , position , true , & sp :: ItemRc :: new (sp :: VRcMapped :: origin (& _self . self_weak . get () . unwrap () . upgrade () . unwrap ()) , _self . tree_index . get ())) }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                 + {
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1f64 as f64) * (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_84_state = ({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_84_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_84_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (251658240f64 as u32) }
                                )) as _ }
                             else {
                                 if ((r#tmp_root_84_state . clone () as f32) == (3f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (2163866105f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3019898879f64 as u32) }
                                    ) }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_84_state = ({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_84_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_84_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 InnerFluentPalette_129 :: FIELD_OFFSETS . r#control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 200f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (3f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_84_state = ({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_84_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_84_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                                ) }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Left) as sp :: r#TextHorizontalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + {
                         * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                    ) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_84_state = ({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_84_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_84_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2332033023f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                ) }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set ({
                 (sp :: r#ImageFit :: r#Contain) as sp :: r#ImageFit }
            ) ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_4 . into () , sp :: Slice :: from_slice (b"svg"))) as sp :: Image }
            ) ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (12f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerComboBoxBase_root_70 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#base_85 }
             . apply_pin (x)) ,) ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComboBox_root_84 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_90 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = (((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (160f64 as sp :: Coord) . max (((({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = (((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 0f64 as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComboBox_root_84 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_90 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComboBox_root_84 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_90 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (((1f64 as f64) * (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord , ((1f64 as f64) * (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
                ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 12f64 as sp :: Coord , ({
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 2f64 as sp :: Coord ,) , 4u32 ..= 5u32 => return {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . item_geometry (index - 4u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Combobox , 6u32 => sp :: r#AccessibleRole :: r#Text , 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessible_role (0) , 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessible_role (index - 4u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (6u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (({
                     InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                 + {
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_value }
                ) . apply_pin (_self) . get ()) , (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (4u32 ..= 5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessible_string_property (index - 4u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (4u32 ..= 5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . accessibility_action (index - 4u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 4u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_85 }
                 . apply_pin (_self) . item_element_infos (index - 4u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_popup_93 {
         r#popup_93 : sp :: r#WindowItem , r#_shadow_94 : sp :: r#BoxShadow , r#rectangle_95 : sp :: r#BasicBorderRectangle , r#rectangle_96 : sp :: r#BasicBorderRectangle , r#flickable_98 : sp :: r#Flickable , r#flickable_viewport_99 : sp :: r#Empty , r#vertical_bar_visibility_111 : sp :: r#Clip , r#horizontal_bar_visibility_113 : sp :: r#Clip , r#vertical_bar_112 : InnerScrollBar_root_73 , r#horizontal_bar_114 : InnerScrollBar_root_73 , r#popup_93_empty_100_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#popup_93_empty_100_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#popup_93_empty_100_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#popup_93_empty_97_visible_height : sp :: Property < sp :: LogicalLength > , r#popup_93_empty_97_visible_width : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_horizontal_stretch : sp :: Property < f32 > , r#popup_93_flickable_98_max_height : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_max_width : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_min_height : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_min_width : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_preferred_height : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_preferred_width : sp :: Property < sp :: LogicalLength > , r#popup_93_flickable_98_vertical_stretch : sp :: Property < f32 > , r#popup_93_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#popup_93_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#popup_93_rectangle_95_width : sp :: Property < sp :: LogicalLength > , r#popup_93_x : sp :: Property < sp :: LogicalLength > , r#popup_93_y : sp :: Property < sp :: LogicalLength > , repeater0 : sp :: Repeater < InnerComponent_empty_101 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_popup_93 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_popup_93 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     ((_self . parent . upgrade () . as_ref () . map (| x | ({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
                 }
            ) ;
             InnerScrollBar_root_73 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 9u32 - 1 , tree_index_of_first_child + 10u32 - 1) ;
             InnerScrollBar_root_73 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 20u32 - 1 , tree_index_of_first_child + 21u32 - 1) ;
             sp :: Property :: link_two_way (({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
            ) . apply_pin (_self) , ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self)) ;
             sp :: Property :: link_two_way (({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_value }
            ) . apply_pin (_self) , ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self)) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 1usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                         sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Start as _ , r#cells : r#cells . clone () as _ , r#padding : {
                                 let mut the_struct = sp :: Padding :: default () ;
                                 the_struct . r#begin = 4f64 as _ ;
                                 the_struct . r#end = 4f64 as _ ;
                                 the_struct }
                             as _ , r#size : ({
                                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as _ , r#spacing : 0f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info_ortho (r#cells . clone () as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 4f64 as _ ;
                             the_struct . r#end = 4f64 as _ ;
                             the_struct }
                         as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info (r#cells . clone () as _ , 0f64 as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 4f64 as _ ;
                             the_struct . r#end = 4f64 as _ ;
                             the_struct }
                         as _ , sp :: r#LayoutAlignment :: r#Start as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                     + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_rectangle_95_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((((6f64 as f32) . min ((match & (_self . parent . upgrade () . as_ref () . map (| x | ({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () {
                         x => {
                             x . model_tracker () . track_row_count_changes () ;
                             x . row_count () as i32 }
                         }
                     as f32)) as i32) as f64) * (40f64 as f64)) as f64) + (8f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_max_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_min_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_preferred_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#stretch = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_horizontal_stretch }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ))))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_max_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_min_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_preferred_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#stretch = ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_flickable_98_vertical_stretch }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ))))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_rectangle_95_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                     + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (- 4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#blur) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (16f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
                 + sp :: r#BoxShadow :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (1107296256f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (603979776f64 as u32) }
                    ) . color ()) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_y) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (8f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4281084972f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4293980400f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (855638016f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (251658240f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#interactive) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layoutinfo_v }
                    ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layoutinfo_h }
                    ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
                 + sp :: r#Clip :: FIELD_OFFSETS . r#clip) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (! ((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as f32) > (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as f32))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
            ) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_page_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
                 + sp :: r#Clip :: FIELD_OFFSETS . r#clip) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (! ((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as f32) > (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as f32))) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_maximum }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_page_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 + {
                     * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_y }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                    ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#always_on_top) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#icon) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#no_frame) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#resize_border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#title) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#blur) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_x) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_y) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#interactive) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_horizontal }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73_x }
            ) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerScrollBar_root_73 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
             . apply_pin (x)) ,) ;
             InnerScrollBar_root_73 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
             . apply_pin (x)) ,) ;
             {
                 }
             ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_layoutinfo_h }
                ) . apply_pin (_self) . get () , sp :: Orientation :: Vertical => ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_layoutinfo_v }
                ) . apply_pin (_self) . get () , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_popup_93 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_101 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 9u32 => (({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 14f64 as sp :: Coord , ((((({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord , 0f64 as sp :: Coord ,) , 20u32 => (14f64 as sp :: Coord , ({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , ((((({
                     * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_97_visible_height }
                ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord ,) , 10u32 ..= 19u32 => return {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . item_geometry (index - 10u32 + 1) , 21u32 ..= 30u32 => return {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . item_geometry (index - 21u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessible_role (0) , 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessible_role (index - 10u32 + 1) , 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessible_role (0) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessible_role (index - 21u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (10u32 ..= 19u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessible_string_property (index - 10u32 + 1 , what) , (20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (21u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessible_string_property (index - 21u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (10u32 ..= 19u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . accessibility_action (index - 10u32 + 1 , action) , (20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (21u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . accessibility_action (index - 21u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 10u32 + 1) , 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 21u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_112 }
                 . apply_pin (_self) . item_element_infos (index - 10u32 + 1) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_114 }
                 . apply_pin (_self) . item_element_infos (index - 21u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_empty_101 {
         r#empty_101 : sp :: r#Empty , r#i_background_105 : sp :: r#BasicBorderRectangle , r#i_layout_106 : sp :: r#Empty , r#i_text_107 : sp :: r#ComplexText , r#i_selector_108 : sp :: r#BasicBorderRectangle , r#touch_area_109 : sp :: r#TouchArea , r#model_data : sp :: Property < sp :: SharedString > , r#model_index : sp :: Property < i32 > , r#empty_101_height : sp :: Property < sp :: LogicalLength > , r#empty_101_i_background_105_width : sp :: Property < sp :: LogicalLength > , r#empty_101_i_layout_106_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#empty_101_i_layout_106_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#empty_101_i_layout_106_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#empty_101_i_selector_108_height : sp :: Property < sp :: LogicalLength > , r#empty_101_is_selected : sp :: Property < bool > , r#empty_101_state : sp :: Property < i32 > , repeater0 : sp :: Repeater < InnerComponent_rectangle_102 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_empty_101 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_93 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_empty_101 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (false as bool)) as _ }
                 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [1usize] as usize) + ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
                        ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_background_105_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#tmp_empty_100_padding = 4f64 ;
                         ;
                         ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                             * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                         + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                     as f64) - (6f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 16f64 as _ ;
                             the_struct . r#end = 16f64 as _ ;
                             the_struct }
                         as _ , r#size : ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_background_105_width }
                        ) . apply_pin (_self) . get () . get () as _ , r#spacing : 4f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                        ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                    ]) as _ , 4f64 as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 16f64 as _ ;
                         the_struct . r#end = 16f64 as _ ;
                         the_struct }
                     as _ , sp :: r#LayoutAlignment :: r#Stretch as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_selector_108_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ({
                         let r#tmp_empty_101_state = ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_empty_101_state . clone () as f32) == (2f64 as f32)) {
                             (if ({
                                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_is_selected }
                            ) . apply_pin (_self) . get () {
                                 (16f64) as _ }
                             else {
                                 0f64 }
                            ) as _ }
                         else {
                             if ((r#tmp_empty_101_state . clone () as f32) == (3f64 as f32)) {
                                 (16f64) as _ }
                             else {
                                 0f64 }
                             }
                         }
                     as sp :: Coord)) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: CubicBezier ([0f32 , 0f32 , 0.58f32 , 1f32]) as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_is_selected }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
                    ) . apply_pin (_self) . get () as f32) == ((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                     + InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_current_index) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () as f32))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             if ({
                                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_is_selected }
                            ) . apply_pin (_self) . get () {
                                 (3f64) as _ }
                             else {
                                 0f64 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_empty_101_state = ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_empty_101_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_is_selected }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (167772160f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (83886080f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_empty_101_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_is_selected }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (83886080f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (167772160f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_empty_101_state . clone () as f32) == (3f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (167772160f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32)) }
                                 }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                        ) }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 200f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Left) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#overflow) . apply_pin (_self) . set ({
                 (sp :: r#TextOverflow :: r#Elide) as sp :: r#TextOverflow }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         let mut the_struct = slint :: StandardListViewItem :: default () ;
                         the_struct . r#text = ({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_data }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ) . r#text) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             {
                                 let _ = _self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 . apply_pin (x . as_pin_ref ()) . r#fn_select (({
                                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
                                ) . apply_pin (_self) . get () as _)) ;
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#overflow) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke_style) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_empty_101 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_102 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_h }
                        ) . apply_pin (_self) . get ()) . r#min as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (40f64 as sp :: Coord) . max (((({
                             * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = 0f64 as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_empty_101 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_102 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_empty_101 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_102 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . get () as usize }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , {
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as sp :: Coord , 4f64 as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93_empty_100_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [0usize] as usize) + ({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
                    ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord ,) , 2u32 => (((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as sp :: Coord , (((({
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as f64) - ((({
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 3u32 => (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , {
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_selector_108_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 3f64 as sp :: Coord , 0f64 as sp :: Coord , ((((((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_selector_108_height }
                ) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 6u32 => (((({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , ({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_i_layout_106_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 4u32 => sp :: r#AccessibleRole :: r#ListItem , 6u32 => sp :: r#AccessibleRole :: r#Text , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (6u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (({
                     let mut the_struct = slint :: StandardListViewItem :: default () ;
                     the_struct . r#text = ({
                         * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_data }
                    ) . apply_pin (_self) . get () as _ ;
                     the_struct }
                ) . r#text) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_102 {
         r#rectangle_102 : sp :: r#BasicBorderRectangle , r#rectangle_103 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_102 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_101 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_102 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , {
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_100_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_100_padding . clone () as f64)) as f64) - (r#tmp_empty_100_padding . clone () as f64)) }
                 as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_rectangle_102 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_101 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_101 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             2usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_102 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_102 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_102 :: FIELD_OFFSETS . r#rectangle_103 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_102) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_102 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_102 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_102 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_102 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 1u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_102 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_102 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     impl InnerComponent_empty_101 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_93 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_93 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             7usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 0u32 , parent_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 4u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 7u32 , parent_index : 0u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 1u32 , children_index : 6u32 , parent_index : 2u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 7u32 , parent_index : 2u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 7u32 , parent_index : 4u32 , item_array_index : 5u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_empty_101 , sp :: ItemVTable , sp :: AllowPin > ;
             6usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#empty_101 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_background_105 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#touch_area_109 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_layout_106 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_selector_108 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#i_text_107 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_empty_101) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_empty_101 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_empty_101 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_empty_101 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_empty_101 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 8u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_empty_101 {
         type Data = sp :: SharedString ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . set (_index as _) ;
             ({
                 * & InnerComponent_empty_101 :: FIELD_OFFSETS . r#model_data }
            ) . apply_pin (_self) . set (_data) ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_empty_101 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     impl InnerComponent_popup_93 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             Self :: user_init (sp :: VRc :: map (self_rc . clone () , | x | x)) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             31usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 3u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 4u32 , children_index : 3u32 , parent_index : 0u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 7u32 , parent_index : 2u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 7u32 , parent_index : 2u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 9u32 , parent_index : 2u32 , item_array_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 20u32 , parent_index : 2u32 , item_array_index : 6u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 8u32 , parent_index : 4u32 , item_array_index : 7u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 0u32 , parent_index : 7u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 4u32 , children_index : 10u32 , parent_index : 5u32 , item_array_index : 8u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 14u32 , parent_index : 9u32 , item_array_index : 9u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 14u32 , parent_index : 9u32 , item_array_index : 10u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 14u32 , parent_index : 9u32 , item_array_index : 11u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 17u32 , parent_index : 9u32 , item_array_index : 12u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 15u32 , parent_index : 12u32 , item_array_index : 13u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 16u32 , parent_index : 14u32 , item_array_index : 14u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 17u32 , parent_index : 15u32 , item_array_index : 15u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 18u32 , parent_index : 13u32 , item_array_index : 16u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 19u32 , parent_index : 17u32 , item_array_index : 17u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 20u32 , parent_index : 18u32 , item_array_index : 18u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 4u32 , children_index : 21u32 , parent_index : 6u32 , item_array_index : 19u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 25u32 , parent_index : 20u32 , item_array_index : 20u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 25u32 , parent_index : 20u32 , item_array_index : 21u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 25u32 , parent_index : 20u32 , item_array_index : 22u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 28u32 , parent_index : 20u32 , item_array_index : 23u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 26u32 , parent_index : 23u32 , item_array_index : 24u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 27u32 , parent_index : 25u32 , item_array_index : 25u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 28u32 , parent_index : 26u32 , item_array_index : 26u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 29u32 , parent_index : 24u32 , item_array_index : 27u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 30u32 , parent_index : 28u32 , item_array_index : 28u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 31u32 , parent_index : 29u32 , item_array_index : 29u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_popup_93 , sp :: ItemVTable , sp :: AllowPin > ;
             30usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#popup_93 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#_shadow_94 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_95 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#rectangle_96 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_98 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_visibility_111 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_visibility_113 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_93 :: FIELD_OFFSETS . r#flickable_viewport_99 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_opacity_76 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_opacity_80 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_78 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_82 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#vertical_bar_112 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#root_73 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#thumb_74 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#touch_area_75 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_opacity_76 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_opacity_80 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#up_scroll_button_77 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_78 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_79 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#down_scroll_button_81 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_opacity_82 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_93 :: FIELD_OFFSETS . r#horizontal_bar_114 }
             + {
                 * & InnerScrollBar_root_73 :: FIELD_OFFSETS . r#icon_83 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_popup_93) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_popup_93 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_popup_93 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_popup_93 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_popup_93 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_90 {
         r#rectangle_90 : sp :: r#BasicBorderRectangle , r#rectangle_91 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_90 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_90 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (3f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_rectangle_90 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_84 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             2usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_90 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_90 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_90 :: FIELD_OFFSETS . r#rectangle_91 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_90) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_90 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_90 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_90 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_90 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 3u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_90 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_90 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerCheckBox_root_115 {
         r#root_115 : sp :: r#Empty , r#i_background_117 : sp :: r#BasicBorderRectangle , r#i_border_118 : sp :: r#BasicBorderRectangle , r#i_icon_visibility_119 : sp :: r#Clip , r#i_icon_120 : sp :: r#ImageItem , r#i_touch_area_123 : sp :: r#TouchArea , r#i_focus_scope_124 : sp :: r#FocusScope , r#root_115_accessible_checked : sp :: Property < bool > , r#root_115_has_focus : sp :: Property < bool > , r#root_115_height : sp :: Property < sp :: LogicalLength > , r#root_115_i_background_117_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_115_i_background_117_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_115_i_icon_120_horizontal_stretch : sp :: Property < f32 > , r#root_115_i_icon_120_max_width : sp :: Property < sp :: LogicalLength > , r#root_115_i_icon_120_min_width : sp :: Property < sp :: LogicalLength > , r#root_115_i_icon_120_preferred_width : sp :: Property < sp :: LogicalLength > , r#root_115_i_layout_116_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_115_i_layout_116_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_115_i_layout_116_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_115_state : sp :: Property < i32 > , r#root_115_text_color : sp :: Property < sp :: Color > , r#root_115_width : sp :: Property < sp :: LogicalLength > , r#root_115_x : sp :: Property < sp :: LogicalLength > , r#root_115_y : sp :: Property < sp :: LogicalLength > , r#root_115_accessible_action_default : sp :: Callback < () , () > , r#root_115_toggled : sp :: Callback < () , () > , repeater0 : sp :: Repeater < InnerComponent_text_121 > , repeater1 : sp :: Repeater < InnerComponent_rectangle_125 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerCheckBox_root_115 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerCheckBox_root_115 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (false as bool)) as _ }
                 }
            ) ;
             _self . repeater1 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (((({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_has_focus }
                    ) . apply_pin (_self) . get ()) && (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ())) as bool)) as _ }
                 }
            ) ;
             sp :: Property :: link_two_way (({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self)) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_action_default }
                ) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                            ) . apply_pin (_self) . set (! ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                            ) . apply_pin (_self) . get () as _) ;
                             ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_toggled }
                            ) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (false) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_has_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_background_117_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_max_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_min_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_preferred_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#stretch = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_horizontal_stretch }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_background_117_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (sp :: Item :: layout_info (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_icon_120_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 1usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = ({
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_background_117_layoutinfo_h }
                                ) . apply_pin (_self) . get () ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 18f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 18f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ) ;
                         InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                         sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : r#cells . clone () as _ , r#padding : {
                                 let mut the_struct = sp :: Padding :: default () ;
                                 the_struct . r#begin = 8f64 as _ ;
                                 the_struct . r#end = if true {
                                     (8f64) as _ }
                                 else {
                                     12f64 }
                                 as _ ;
                                 the_struct }
                             as _ , r#size : ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
                            ) . apply_pin (_self) . get () . get () as _ , r#spacing : 12f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = ({
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_background_117_layoutinfo_h }
                                ) . apply_pin (_self) . get () ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 18f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 18f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ) ;
                         InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info (r#cells . clone () as _ , 12f64 as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 8f64 as _ ;
                             the_struct . r#end = if true {
                                 (8f64) as _ }
                             else {
                                 12f64 }
                             as _ ;
                             the_struct }
                         as _ , sp :: r#LayoutAlignment :: r#Stretch as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = ({
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_background_117_layoutinfo_v }
                                ) . apply_pin (_self) . get () ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 18f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 18f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ) ;
                         InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info_ortho (r#cells . clone () as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_115_enabled = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                         + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () ;
                         ;
                         if ! r#tmp_root_115_enabled . clone () {
                             (1f64) as _ }
                         else {
                             if ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                                 (2f64) as _ }
                             else {
                                 if ({
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
                                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                                     (3f64) as _ }
                                 else {
                                     if ((({
                                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                                    ) . apply_pin (_self) . get ()) && (r#tmp_root_115_enabled . clone ())) {
                                         (4f64) as _ }
                                     else {
                                         0f64 }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_text_color }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                        ) . color ()) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        ) . color () }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 200f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_115_state = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_115_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (704643071f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (939524096f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32)) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_115_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (3428896255f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3422576568f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (318767103f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (385875968f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_root_115_state . clone () as f32) == (3f64 as f32)) {
                                     (if ({
                                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                                    ) . apply_pin (_self) . get () {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (3865103871f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (3858784184f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (251658240f64 as u32) }
                                        ) }
                                    ) as _ }
                                 else {
                                     if ((r#tmp_root_115_state . clone () as f32) == (4f64 as f32)) {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (436207616f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (83886080f64 as u32) }
                                        ) }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_115_state = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_115_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (704643071f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (939524096f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_115_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (704643071f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (939524096f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2583691263f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                ) }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                    ) . apply_pin (_self) . get () {
                         (0f64) as _ }
                     else {
                         1f64 }
                     as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
                 + sp :: r#Clip :: FIELD_OFFSETS . r#clip) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (! ({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                    ) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_115_state = ({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_115_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (2281701375f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_115_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2147483648f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (3019898879f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                ) }
                             }
                         }
                    ) as _ }
                 , {
                     let mut the_struct = sp :: PropertyAnimation :: default () ;
                     the_struct . r#delay = 0f64 as _ ;
                     the_struct . r#duration = 150f64 as _ ;
                     the_struct . r#easing = sp :: EasingCurve :: Linear as _ ;
                     the_struct . r#iteration_count = 1f64 as _ ;
                     the_struct }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#image_implicit_size = sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_5 . into () , sp :: Slice :: from_slice (b"svg")) . size () ;
                         ;
                         (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                     as f64) * (12f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set ({
                 (sp :: r#ImageFit :: r#Contain) as sp :: r#ImageFit }
            ) ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_5 . into () , sp :: Slice :: from_slice (b"svg"))) as sp :: Image }
            ) ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (12f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if ({
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                                 ({
                                     ({
                                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                                    ) . apply_pin (_self) . set (! ({
                                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                                    ) . apply_pin (_self) . get () as _) ;
                                     ({
                                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_toggled }
                                    ) . apply_pin (_self) . call (& ()) }
                                ) ;
                                 }
                             else {
                                 {
                                     }
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (true) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression8 = {
                                 let r#return_check_merge12 = if ! (((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from (" ")))) || ((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\n"))))) {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         ({
                                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) . call (& ()) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge12 . clone ()) . 0 {
                                     ((false , {
                                         sp :: r#EventResult :: r#Reject }
                                     ,)) as _ }
                                 else {
                                     (false , (r#return_check_merge12 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression8 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression8 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 1u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_125 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater1 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => (({
                     let mut the_struct = sp :: LayoutInfo :: default () ;
                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                     the_struct . r#max_percent = 100f64 as _ ;
                     the_struct . r#min = 0f64 as _ ;
                     the_struct . r#min_percent = 0f64 as _ ;
                     the_struct . r#preferred = 0f64 as _ ;
                     the_struct . r#stretch = 1f64 as _ ;
                     the_struct }
                ) + (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_h }
                ) . apply_pin (_self) . get ())) , sp :: Orientation :: Vertical => {
                     let r#layout_info = (({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + (({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_v }
                    ) . apply_pin (_self) . get ())) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_v }
                        ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 1u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_125 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater1 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_121 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 1u32 => {
                     InnerCheckBox_root_115 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_125 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater1 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (18f64 as sp :: Coord , 18f64 as sp :: Coord , ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , ((((({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
                ) . apply_pin (_self) . get () . get () as f64) - (18f64 as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 3u32 => (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (18f64 as sp :: Coord , 18f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 8u32 => ((({
                     let r#image_implicit_size = sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_5 . into () , sp :: Slice :: from_slice (b"svg")) . size () ;
                     ;
                     (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                 as f64) * (12f64 as f64)) as sp :: Coord , 12f64 as sp :: Coord , 3f64 as sp :: Coord , ((((18f64 as f64) - ((({
                     let r#image_implicit_size = sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_5 . into () , sp :: Slice :: from_slice (b"svg")) . size () ;
                     ;
                     (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                 as f64) * (12f64 as f64)) as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Checkbox , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (0u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if true {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (0u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (0u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (0u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: SupportedAccessibilityAction :: r#Default , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_text_121 {
         r#text_121 : sp :: r#SimpleText , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_text_121 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_text_121 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor ((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_text_color) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ())) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Left) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [2usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Text , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (0u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_text_121 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             1usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_text_121 , sp :: ItemVTable , sp :: AllowPin > ;
             1usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_text_121 :: FIELD_OFFSETS . r#text_121 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_text_121) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_text_121 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_text_121 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_text_121 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_text_121 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 2u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_text_121 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_text_121 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_125 {
         r#rectangle_125 : sp :: r#BasicBorderRectangle , r#rectangle_126 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_125 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_125 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
                ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (((_self . parent . upgrade () . as_ref () . map (| x | (InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_rectangle_125 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerCheckBox_root_115 > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             2usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_125 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_125 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_125 :: FIELD_OFFSETS . r#rectangle_126 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_125) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_125 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_125 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_125 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_125 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 5u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_125 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_125 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] pub struct InnerApp {
         r#root_1 : sp :: r#WindowItem , r#sidebar_3 : InnerSideBar_root_42 , r#root_1_empty_2_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_1_empty_2_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_1_empty_2_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_1_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_1_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , repeater0 : sp :: Repeater < InnerComponent_window_4 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerApp >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerApp {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (((({
                         InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                     + {
                         * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_current_item }
                    ) . apply_pin (_self) . get () as f32) == ((0f64 as i32) as f32)) as bool)) as _ }
                 }
            ) ;
             InnerSideBar_root_42 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#sidebar_3 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 1u32 - 1 , tree_index_of_first_child + 3u32 - 1) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278225032f64 as u32))) as slint :: Brush }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 1usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + (({
                                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                                 + {
                                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_h }
                                ) . apply_pin (_self) . get ())) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 180f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 180f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ) ;
                         InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                         sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : r#cells . clone () as _ , r#padding : {
                                 let mut the_struct = sp :: Padding :: default () ;
                                 the_struct . r#begin = 0f64 as _ ;
                                 the_struct . r#end = 0f64 as _ ;
                                 the_struct }
                             as _ , r#size : 800f64 as _ , r#spacing : 0f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + (({
                                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                                 + {
                                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_h }
                                ) . apply_pin (_self) . get ())) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 180f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 180f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ) ;
                         InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info (r#cells . clone () as _ , 0f64 as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , sp :: r#LayoutAlignment :: r#Stretch as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (1usize + _self . repeater0 . len ()) ;
                         items_vec . push ({
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + (({
                                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                             + {
                                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_empty_45_layoutinfo_v }
                            ) . apply_pin (_self) . get ())) as _ ;
                             the_struct }
                        ) ;
                         InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                         sp :: r#box_layout_info_ortho (r#cells . clone () as _ , & {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _) }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (800f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layoutinfo_h }
                    ) . apply_pin (_self) . get ()))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layoutinfo_v }
                    ) . apply_pin (_self) . get ()))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#title) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("Google Search Helper")) as _ , (sp :: SharedString :: from ("App")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _)) as _ }
                ) ;
                 }
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (800f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (800f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                 + {
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_model }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (sp :: VecModel :: < sp :: SharedString > :: from (sp :: vec ! [slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("SearchHelper")) as _ , (sp :: SharedString :: from ("Main")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _) as _ , slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("Tutorial")) as _ , (sp :: SharedString :: from ("Main")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _) as _ , slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("Settings")) as _ , (sp :: SharedString :: from ("Main")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _) as _]))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                 + {
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("Google Search Helper")) as _ , (sp :: SharedString :: from ("App")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                 + {
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layout_cache }
                    ) . apply_pin (_self) . get () [0usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#always_on_top) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#icon) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#no_frame) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#resize_border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_height }
            ) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerSideBar_root_42 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#sidebar_3 }
             . apply_pin (x)) ,) ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 1u32 ..= 1u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 1u32 , order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = ({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_layoutinfo_h }
                    ) . apply_pin (_self) . get () ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 800f64 as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = 800f64 as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = ({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_layoutinfo_v }
                    ) . apply_pin (_self) . get () ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 800f64 as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = 800f64 as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 1u32 ..= 1u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                     . apply_pin (_self) . subtree_range (dyn_index - 1u32) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerApp :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_window_4 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 1u32 ..= 1u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                     . apply_pin (_self) . subtree_component (dyn_index - 1u32 , subtree_index , result) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (800f64 as sp :: Coord , 800f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (800f64 as sp :: Coord , 180f64 as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 ..= 9u32 => return {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . item_geometry (index - 3u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 1u32 => sp :: r#AccessibleRole :: r#Tab , 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessible_role (0) , 3u32 ..= 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessible_role (index - 3u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (1u32 , sp :: AccessibleStringProperty :: r#DelegateFocus) => sp :: Some (sp :: format ! ("{}" , (({
                     InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
                 + {
                     * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42_accessible_delegate_focus }
                ) . apply_pin (_self) . get ()) as f32)) , (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (3u32 ..= 9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessible_string_property (index - 3u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (3u32 ..= 9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . accessibility_action (index - 3u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 3u32 ..= 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 3u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 3u32 ..= 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#sidebar_3 }
                 . apply_pin (_self) . item_element_infos (index - 3u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_window_4 {
         r#window_4 : sp :: r#WindowItem , r#rectangle_5 : sp :: r#Empty , r#rectangle_6 : sp :: r#BasicBorderRectangle , r#textinput_7 : sp :: r#TextInput , r#empty_10 : sp :: r#Empty , r#empty_11 : sp :: r#Empty , r#text_12 : sp :: r#SimpleText , r#empty_14 : sp :: r#Empty , r#text_15 : sp :: r#SimpleText , r#empty_17 : sp :: r#Empty , r#text_18 : sp :: r#SimpleText , r#rectangle_19 : sp :: r#BasicBorderRectangle , r#textinput_20 : sp :: r#TextInput , r#empty_21 : sp :: r#Empty , r#text_22 : sp :: r#SimpleText , r#rectangle_23 : sp :: r#BasicBorderRectangle , r#textinput_24 : sp :: r#TextInput , r#empty_25 : sp :: r#Empty , r#text_26 : sp :: r#SimpleText , r#rectangle_27 : sp :: r#BasicBorderRectangle , r#textinput_28 : sp :: r#TextInput , r#empty_29 : sp :: r#Empty , r#text_30 : sp :: r#SimpleText , r#empty_32 : sp :: r#Empty , r#text_33 : sp :: r#SimpleText , r#rectangle_34 : sp :: r#BasicBorderRectangle , r#textinput_35 : sp :: r#TextInput , r#empty_36 : sp :: r#Empty , r#text_37 : sp :: r#SimpleText , r#rectangle_38 : sp :: r#BasicBorderRectangle , r#textinput_39 : sp :: r#TextInput , r#button_8 : InnerButton_root_57 , r#button_9 : InnerButton_root_57 , r#combobox_13 : InnerComboBox_root_84 , r#checkbox_16 : InnerCheckBox_root_115 , r#checkbox_31 : InnerCheckBox_root_115 , r#window_4_empty_10_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_11_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_11_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_14_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_14_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_17_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_17_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_21_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_21_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_25_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_25_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_29_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_29_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_32_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_32_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_empty_36_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#window_4_empty_36_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#window_4_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#window_4_textinput_20_horizontal_stretch : sp :: Property < f32 > , r#window_4_textinput_20_max_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_max_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_min_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_min_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_preferred_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_preferred_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_20_vertical_stretch : sp :: Property < f32 > , r#window_4_textinput_24_horizontal_stretch : sp :: Property < f32 > , r#window_4_textinput_24_max_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_max_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_min_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_min_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_preferred_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_preferred_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_24_vertical_stretch : sp :: Property < f32 > , r#window_4_textinput_28_horizontal_stretch : sp :: Property < f32 > , r#window_4_textinput_28_max_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_max_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_min_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_min_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_preferred_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_preferred_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_28_vertical_stretch : sp :: Property < f32 > , r#window_4_textinput_35_horizontal_stretch : sp :: Property < f32 > , r#window_4_textinput_35_max_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_max_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_min_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_min_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_preferred_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_preferred_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_35_vertical_stretch : sp :: Property < f32 > , r#window_4_textinput_39_horizontal_stretch : sp :: Property < f32 > , r#window_4_textinput_39_max_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_max_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_min_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_min_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_preferred_height : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_preferred_width : sp :: Property < sp :: LogicalLength > , r#window_4_textinput_39_vertical_stretch : sp :: Property < f32 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_window_4 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerApp > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_window_4 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             InnerButton_root_57 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_8 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 5u32 - 1 , tree_index_of_first_child + 7u32 - 1) ;
             InnerButton_root_57 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_9 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 6u32 - 1 , tree_index_of_first_child + 14u32 - 1) ;
             InnerComboBox_root_84 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#combobox_13 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 30u32 - 1 , tree_index_of_first_child + 31u32 - 1) ;
             InnerCheckBox_root_115 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#checkbox_16 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 39u32 - 1 , tree_index_of_first_child + 40u32 - 1) ;
             InnerCheckBox_root_115 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#checkbox_31 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 58u32 - 1 , tree_index_of_first_child + 59u32 - 1) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278225032f64 as u32))) as slint :: Brush }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layoutinfo_v }
                            ) . apply_pin (_self) . get () as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 30f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (((({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ))) + ((({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + (({
                                     InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
                                 + {
                                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_h }
                                ) . apply_pin (_self) . get ())))) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (((({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ))) + ((({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + (({
                                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
                             + {
                                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_layout_87_layoutinfo_v }
                            ) . apply_pin (_self) . get ())))) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 30f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 30f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = 0f64 as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + (({
                                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
                                 + {
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_h }
                                ) . apply_pin (_self) . get ())) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + (({
                                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
                             + {
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_v }
                            ) . apply_pin (_self) . get ())) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 30f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 30f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_max_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_min_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_preferred_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#stretch = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_horizontal_stretch }
                                    ) . apply_pin (_self) . get () as _ ;
                                     the_struct }
                                )) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_max_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_min_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_preferred_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#stretch = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_vertical_stretch }
                                ) . apply_pin (_self) . get () as _ ;
                                 the_struct }
                            )) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 20f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 20f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_max_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_min_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_preferred_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#stretch = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_horizontal_stretch }
                                    ) . apply_pin (_self) . get () as _ ;
                                     the_struct }
                                )) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_max_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_min_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_preferred_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#stretch = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_vertical_stretch }
                                ) . apply_pin (_self) . get () as _ ;
                                 the_struct }
                            )) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 20f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 20f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_max_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_min_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_preferred_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#stretch = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_horizontal_stretch }
                                    ) . apply_pin (_self) . get () as _ ;
                                     the_struct }
                                )) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_max_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_min_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_preferred_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#stretch = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_vertical_stretch }
                                ) . apply_pin (_self) . get () as _ ;
                                 the_struct }
                            )) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 20f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 20f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + (({
                                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
                                 + {
                                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_h }
                                ) . apply_pin (_self) . get ())) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 80f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 80f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + (({
                                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
                             + {
                                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_i_layout_116_layoutinfo_v }
                            ) . apply_pin (_self) . get ())) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 30f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 30f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_max_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_min_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_preferred_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#stretch = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_horizontal_stretch }
                                    ) . apply_pin (_self) . get () as _ ;
                                     the_struct }
                                )) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 100f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 100f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_max_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_min_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_preferred_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#stretch = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_vertical_stretch }
                                ) . apply_pin (_self) . get () as _ ;
                                 the_struct }
                            )) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 20f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 20f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = (({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = 0f64 as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = 0f64 as _ ;
                                     the_struct . r#stretch = 1f64 as _ ;
                                     the_struct }
                                ) + ({
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_max_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#max_percent = 100f64 as _ ;
                                     the_struct . r#min = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_min_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#min_percent = 0f64 as _ ;
                                     the_struct . r#preferred = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_preferred_width }
                                    ) . apply_pin (_self) . get () . get () as _ ;
                                     the_struct . r#stretch = ({
                                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_horizontal_stretch }
                                    ) . apply_pin (_self) . get () as _ ;
                                     the_struct }
                                )) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = 100f64 as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = 100f64 as _ ;
                                     the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                     the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                     the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                     the_struct }
                                 }
                             as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 0f64 as _ ;
                             the_struct . r#end = 0f64 as _ ;
                             the_struct }
                         as _ , r#size : 500f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = (({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = 0f64 as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = 0f64 as _ ;
                                 the_struct . r#stretch = 1f64 as _ ;
                                 the_struct }
                            ) + ({
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_max_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#max_percent = 100f64 as _ ;
                                 the_struct . r#min = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_min_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#min_percent = 0f64 as _ ;
                                 the_struct . r#preferred = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_preferred_height }
                                ) . apply_pin (_self) . get () . get () as _ ;
                                 the_struct . r#stretch = ({
                                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_vertical_stretch }
                                ) . apply_pin (_self) . get () as _ ;
                                 the_struct }
                            )) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = 20f64 as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = 20f64 as _ ;
                                 the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                                 the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                                 the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                                 the_struct }
                             }
                         as _ ;
                         the_struct }
                    ]) as _ , & {
                         let mut the_struct = sp :: Padding :: default () ;
                         the_struct . r#begin = 0f64 as _ ;
                         the_struct . r#end = 0f64 as _ ;
                         the_struct }
                     as _)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (800f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) + ((({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ) + ({
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = 340282346638528860000000000000000000000f64 as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = 0f64 as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = 0f64 as _ ;
                         the_struct . r#stretch = 1f64 as _ ;
                         the_struct }
                    ))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_20_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_24_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_28_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_35_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_textinput_39_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#title) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: private_unstable_api :: translate ((sp :: SharedString :: from ("Google Search Helper")) as _ , (sp :: SharedString :: from ("SearchHelper")) as _ , (sp :: SharedString :: from ("GoogleSearchHelper")) as _ , (sp :: Slice :: from_slice (& [])) as _ , (1f64) as _ , (sp :: SharedString :: from ("")) as _)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (620f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4280500561f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (18f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set ({
                 (sp :: r#InputType :: r#Text) as sp :: r#InputType }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Your Search")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (500f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_colorize_icon }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_icon }
            ) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_6 . into () , sp :: Slice :: from_slice (b"png"))) as sp :: Image }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (50f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (500f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_colorize_icon }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (50f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (649f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Type of the search:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
                 + {
                     InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
                 + {
                     * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70_model }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (sp :: VecModel :: < sp :: SharedString > :: from (sp :: vec ! [sp :: SharedString :: from ("Normal") as _ , sp :: SharedString :: from ("pdf") as _ , sp :: SharedString :: from ("png") as _ , sp :: SharedString :: from ("JPEG") as _]))) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
                 + {
                     * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                    ) . apply_pin (_self) . get () [2usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (- 3f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Search as definition:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
                 + {
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                    ) . apply_pin (_self) . get () [2usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (6f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [5usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Particular website:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278190080f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("None")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [7usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Particular word in the title:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278190080f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("None")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [9usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Particular word in the context:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278190080f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("None")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [11usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Search as location:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
                 + {
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                    ) . apply_pin (_self) . get () [2usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (80f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [13usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Results found before date:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278190080f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("YYYY.MM.DD")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (100f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_129 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_129 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                    ) . apply_pin (_self) . get () [15usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Results found after date:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278190080f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("YYYY.MM.DD")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (100f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#always_on_top) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#icon) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#no_frame) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#resize_border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_colorize_icon }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_colorize_icon }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerButton_root_57 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_8 }
             . apply_pin (x)) ,) ;
             InnerButton_root_57 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_9 }
             . apply_pin (x)) ,) ;
             InnerComboBox_root_84 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#combobox_13 }
             . apply_pin (x)) ,) ;
             InnerCheckBox_root_115 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#checkbox_16 }
             . apply_pin (x)) ,) ;
             InnerCheckBox_root_115 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#checkbox_31 }
             . apply_pin (x)) ,) ;
             {
                 }
             ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_8 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 0u32 , order , visitor) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_9 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 3u32 , order , visitor) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_13 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 6u32 , order , visitor) }
                 7u32 ..= 8u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 7u32 , order , visitor) }
                 9u32 ..= 10u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 9u32 , order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = ({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_layoutinfo_h }
                    ) . apply_pin (_self) . get () ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = ({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                         + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                         + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = ({
                         * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_layoutinfo_v }
                    ) . apply_pin (_self) . get () ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = ({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                         + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                         + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = (r#layout_info . clone ()) . r#min_percent as _ ;
                         the_struct . r#preferred = (r#layout_info . clone ()) . r#preferred as _ ;
                         the_struct . r#stretch = (r#layout_info . clone ()) . r#stretch as _ ;
                         the_struct }
                     }
                 , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_8 }
                     . apply_pin (_self) . subtree_range (dyn_index - 0u32) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_9 }
                     . apply_pin (_self) . subtree_range (dyn_index - 3u32) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_13 }
                     . apply_pin (_self) . subtree_range (dyn_index - 6u32) }
                 7u32 ..= 8u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                     . apply_pin (_self) . subtree_range (dyn_index - 7u32) }
                 9u32 ..= 10u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                     . apply_pin (_self) . subtree_range (dyn_index - 9u32) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_8 }
                     . apply_pin (_self) . subtree_component (dyn_index - 0u32 , subtree_index , result) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_9 }
                     . apply_pin (_self) . subtree_component (dyn_index - 3u32 , subtree_index , result) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_13 }
                     . apply_pin (_self) . subtree_component (dyn_index - 6u32 , subtree_index , result) }
                 7u32 ..= 8u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                     . apply_pin (_self) . subtree_component (dyn_index - 7u32 , subtree_index , result) }
                 9u32 ..= 10u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                     . apply_pin (_self) . subtree_component (dyn_index - 9u32 , subtree_index , result) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerApp :: FIELD_OFFSETS . r#root_1_empty_2_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [2usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (30f64 as sp :: Coord , 700f64 as sp :: Coord , ((((({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64) - (700f64 as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as f64) - (30f64 as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 2u32 => (30f64 as sp :: Coord , 500f64 as sp :: Coord , 100f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (30f64 as sp :: Coord , 500f64 as sp :: Coord , 100f64 as sp :: Coord , 50f64 as sp :: Coord ,) , 4u32 => (30f64 as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (30f64 as sp :: Coord , 50f64 as sp :: Coord , 500f64 as sp :: Coord , 1f64 as sp :: Coord ,) , 6u32 => (30f64 as sp :: Coord , 50f64 as sp :: Coord , 649f64 as sp :: Coord , 1f64 as sp :: Coord ,) , 21u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord ,) , 22u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [3usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord ,) , 23u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [5usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [4usize] as sp :: Coord ,) , 24u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [7usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [6usize] as sp :: Coord ,) , 25u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [9usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [8usize] as sp :: Coord ,) , 26u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [11usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [10usize] as sp :: Coord ,) , 27u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [13usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [12usize] as sp :: Coord ,) , 28u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [15usize] as sp :: Coord , 500f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [14usize] as sp :: Coord ,) , 29u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 30u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_11_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , - 3f64 as sp :: Coord ,) , 38u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [3usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 10f64 as sp :: Coord ,) , 39u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_14_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 6f64 as sp :: Coord ,) , 48u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [5usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 20f64 as sp :: Coord ,) , 49u32 => (20f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_17_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 20f64 as sp :: Coord ,) , 50u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , 0f64 as sp :: Coord , - 5f64 as sp :: Coord ,) , 51u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [7usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 40f64 as sp :: Coord ,) , 52u32 => (20f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_21_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 40f64 as sp :: Coord ,) , 53u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , 0f64 as sp :: Coord , - 5f64 as sp :: Coord ,) , 54u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [9usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 60f64 as sp :: Coord ,) , 55u32 => (20f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_25_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 60f64 as sp :: Coord ,) , 56u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , 0f64 as sp :: Coord , - 5f64 as sp :: Coord ,) , 57u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [11usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 80f64 as sp :: Coord ,) , 58u32 => (30f64 as sp :: Coord , 80f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_29_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 80f64 as sp :: Coord ,) , 67u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [13usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 90f64 as sp :: Coord ,) , 68u32 => (20f64 as sp :: Coord , 100f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_32_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 90f64 as sp :: Coord ,) , 69u32 => (30f64 as sp :: Coord , 100f64 as sp :: Coord , 0f64 as sp :: Coord , - 5f64 as sp :: Coord ,) , 70u32 => (({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_10_layout_cache }
                ) . apply_pin (_self) . get () [15usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 110f64 as sp :: Coord ,) , 71u32 => (20f64 as sp :: Coord , 100f64 as sp :: Coord , ({
                     * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4_empty_36_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 110f64 as sp :: Coord ,) , 72u32 => (30f64 as sp :: Coord , 100f64 as sp :: Coord , 0f64 as sp :: Coord , - 5f64 as sp :: Coord ,) , 7u32 ..= 13u32 => return {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . item_geometry (index - 7u32 + 1) , 14u32 ..= 20u32 => return {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . item_geometry (index - 14u32 + 1) , 31u32 ..= 37u32 => return {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . item_geometry (index - 31u32 + 1) , 40u32 ..= 47u32 => return {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . item_geometry (index - 40u32 + 1) , 59u32 ..= 66u32 => return {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . item_geometry (index - 59u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 5u32 => sp :: r#AccessibleRole :: r#Button , 6u32 => sp :: r#AccessibleRole :: r#Button , 29u32 => sp :: r#AccessibleRole :: r#Text , 30u32 => sp :: r#AccessibleRole :: r#Combobox , 38u32 => sp :: r#AccessibleRole :: r#Text , 39u32 => sp :: r#AccessibleRole :: r#Checkbox , 48u32 => sp :: r#AccessibleRole :: r#Text , 51u32 => sp :: r#AccessibleRole :: r#Text , 54u32 => sp :: r#AccessibleRole :: r#Text , 57u32 => sp :: r#AccessibleRole :: r#Text , 58u32 => sp :: r#AccessibleRole :: r#Checkbox , 67u32 => sp :: r#AccessibleRole :: r#Text , 70u32 => sp :: r#AccessibleRole :: r#Text , 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessible_role (0) , 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessible_role (index - 7u32 + 1) , 6u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessible_role (0) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessible_role (index - 14u32 + 1) , 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessible_role (0) , 31u32 ..= 37u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessible_role (index - 31u32 + 1) , 39u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessible_role (0) , 40u32 ..= 47u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessible_role (index - 40u32 + 1) , 58u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessible_role (0) , 59u32 ..= 66u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessible_role (index - 59u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (5u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if false {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (5u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
                 + {
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (5u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , (6u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if false {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (6u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
                 + {
                     * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (6u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , (29u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Type of the search:")) , (38u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Search as definition:")) , (39u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if true {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (39u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
                 + {
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (39u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , (48u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Particular website:")) , (51u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Particular word in the title:")) , (54u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Particular word in the context:")) , (57u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Search as location:")) , (58u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if true {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (58u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
                 + {
                     * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_checked }
                ) . apply_pin (_self) . get () {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (58u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("")) , (67u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Results found before date:")) , (70u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Results found after date:")) , (5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (7u32 ..= 13u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessible_string_property (index - 7u32 + 1 , what) , (6u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (14u32 ..= 20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessible_string_property (index - 14u32 + 1 , what) , (30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (31u32 ..= 37u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessible_string_property (index - 31u32 + 1 , what) , (39u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (40u32 ..= 47u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessible_string_property (index - 40u32 + 1 , what) , (58u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (59u32 ..= 66u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessible_string_property (index - 59u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (5u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
                     + {
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 (6u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
                     + {
                         * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 (39u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
                     + {
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 (58u32 , sp :: AccessibilityAction :: r#Default) => {
                     ({
                         InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
                     + {
                         * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115_accessible_action_default }
                    ) . apply_pin (_self) . call (& ()) }
                 (5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (7u32 ..= 13u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . accessibility_action (index - 7u32 + 1 , action) , (6u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (14u32 ..= 20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . accessibility_action (index - 14u32 + 1 , action) , (30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (31u32 ..= 37u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . accessibility_action (index - 31u32 + 1 , action) , (39u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (40u32 ..= 47u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . accessibility_action (index - 40u32 + 1 , action) , (58u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (59u32 ..= 66u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . accessibility_action (index - 59u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 5u32 => sp :: SupportedAccessibilityAction :: r#Default , 6u32 => sp :: SupportedAccessibilityAction :: r#Default , 39u32 => sp :: SupportedAccessibilityAction :: r#Default , 58u32 => sp :: SupportedAccessibilityAction :: r#Default , 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 7u32 + 1) , 6u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 14u32 + 1) , 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 31u32 ..= 37u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 31u32 + 1) , 39u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 40u32 ..= 47u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 40u32 + 1) , 58u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 59u32 ..= 66u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 59u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_8 }
                 . apply_pin (_self) . item_element_infos (index - 7u32 + 1) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_9 }
                 . apply_pin (_self) . item_element_infos (index - 14u32 + 1) , 31u32 ..= 37u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_13 }
                 . apply_pin (_self) . item_element_infos (index - 31u32 + 1) , 40u32 ..= 47u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_16 }
                 . apply_pin (_self) . item_element_infos (index - 40u32 + 1) , 59u32 ..= 66u32 => {
                     * & Self :: FIELD_OFFSETS . r#checkbox_31 }
                 . apply_pin (_self) . item_element_infos (index - 59u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     impl InnerComponent_window_4 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerApp >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerApp > ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             73usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 4u32 , parent_index : 1u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 8u32 , children_index : 21u32 , parent_index : 1u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 7u32 , parent_index : 2u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 4u32 , children_index : 7u32 , parent_index : 2u32 , item_array_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 4u32 , children_index : 14u32 , parent_index : 2u32 , item_array_index : 6u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 11u32 , parent_index : 5u32 , item_array_index : 7u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 14u32 , parent_index : 5u32 , item_array_index : 8u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 14u32 , parent_index : 5u32 , item_array_index : 9u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 2u32 , parent_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 14u32 , parent_index : 7u32 , item_array_index : 10u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 0u32 , parent_index : 7u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 1u32 , parent_index : 7u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 18u32 , parent_index : 6u32 , item_array_index : 11u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 21u32 , parent_index : 6u32 , item_array_index : 12u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 21u32 , parent_index : 6u32 , item_array_index : 13u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 5u32 , parent_index : 6u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 21u32 , parent_index : 14u32 , item_array_index : 14u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 3u32 , parent_index : 14u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 4u32 , parent_index : 14u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 29u32 , parent_index : 3u32 , item_array_index : 15u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 38u32 , parent_index : 3u32 , item_array_index : 16u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 48u32 , parent_index : 3u32 , item_array_index : 17u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 51u32 , parent_index : 3u32 , item_array_index : 18u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 54u32 , parent_index : 3u32 , item_array_index : 19u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 57u32 , parent_index : 3u32 , item_array_index : 20u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 67u32 , parent_index : 3u32 , item_array_index : 21u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 70u32 , parent_index : 3u32 , item_array_index : 22u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 31u32 , parent_index : 21u32 , item_array_index : 23u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 3u32 , children_index : 31u32 , parent_index : 21u32 , item_array_index : 24u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 34u32 , parent_index : 30u32 , item_array_index : 25u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 36u32 , parent_index : 30u32 , item_array_index : 26u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 6u32 , parent_index : 30u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 35u32 , parent_index : 31u32 , item_array_index : 27u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 36u32 , parent_index : 34u32 , item_array_index : 28u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 38u32 , parent_index : 32u32 , item_array_index : 29u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 38u32 , parent_index : 32u32 , item_array_index : 30u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 40u32 , parent_index : 22u32 , item_array_index : 31u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 5u32 , children_index : 40u32 , parent_index : 22u32 , item_array_index : 32u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 45u32 , parent_index : 39u32 , item_array_index : 33u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 7u32 , parent_index : 39u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 48u32 , parent_index : 39u32 , item_array_index : 34u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 48u32 , parent_index : 39u32 , item_array_index : 35u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 8u32 , parent_index : 39u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 47u32 , parent_index : 40u32 , item_array_index : 36u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 47u32 , parent_index : 40u32 , item_array_index : 37u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 48u32 , parent_index : 46u32 , item_array_index : 38u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 50u32 , parent_index : 23u32 , item_array_index : 39u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 50u32 , parent_index : 23u32 , item_array_index : 40u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 51u32 , parent_index : 49u32 , item_array_index : 41u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 53u32 , parent_index : 24u32 , item_array_index : 42u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 53u32 , parent_index : 24u32 , item_array_index : 43u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 54u32 , parent_index : 52u32 , item_array_index : 44u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 56u32 , parent_index : 25u32 , item_array_index : 45u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 56u32 , parent_index : 25u32 , item_array_index : 46u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 57u32 , parent_index : 55u32 , item_array_index : 47u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 59u32 , parent_index : 26u32 , item_array_index : 48u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 5u32 , children_index : 59u32 , parent_index : 26u32 , item_array_index : 49u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 64u32 , parent_index : 58u32 , item_array_index : 50u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 9u32 , parent_index : 58u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 67u32 , parent_index : 58u32 , item_array_index : 51u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 67u32 , parent_index : 58u32 , item_array_index : 52u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 10u32 , parent_index : 58u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 66u32 , parent_index : 59u32 , item_array_index : 53u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 66u32 , parent_index : 59u32 , item_array_index : 54u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 67u32 , parent_index : 65u32 , item_array_index : 55u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 69u32 , parent_index : 27u32 , item_array_index : 56u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 69u32 , parent_index : 27u32 , item_array_index : 57u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 70u32 , parent_index : 68u32 , item_array_index : 58u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 72u32 , parent_index : 28u32 , item_array_index : 59u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 72u32 , parent_index : 28u32 , item_array_index : 60u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 73u32 , parent_index : 71u32 , item_array_index : 61u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_window_4 , sp :: ItemVTable , sp :: AllowPin > ;
             62usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#window_4 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_5 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_6 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_10 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_7 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#root_57 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_8 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_background_58 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_touch_area_65 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_focus_scope_66 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#button_9 }
             + {
                 * & InnerButton_root_57 :: FIELD_OFFSETS . r#i_border_59 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_11 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_14 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_17 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_21 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_25 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_29 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_32 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#empty_36 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_12 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#root_84 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
             + {
                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#root_70 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#background_86 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
             + {
                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_focus_scope_71 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 InnerComboBox_root_84 :: FIELD_OFFSETS . r#base_85 }
             + {
                 * & InnerComboBoxBase_root_70 :: FIELD_OFFSETS . r#i_touch_area_72 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#text_88 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#combobox_13 }
             + {
                 * & InnerComboBox_root_84 :: FIELD_OFFSETS . r#icon_89 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_15 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_16 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_18 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_19 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_20 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_22 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_23 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_24 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_26 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_27 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_28 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_30 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#root_115 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_background_117 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_touch_area_123 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_focus_scope_124 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_border_118 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_visibility_119 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_window_4 :: FIELD_OFFSETS . r#checkbox_31 }
             + {
                 * & InnerCheckBox_root_115 :: FIELD_OFFSETS . r#i_icon_120 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_33 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_34 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_35 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#text_37 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#rectangle_38 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_window_4 :: FIELD_OFFSETS . r#textinput_39 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_window_4) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_window_4 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_window_4 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_window_4 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_window_4 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 2u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerComponent_window_4 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_window_4 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     impl InnerApp {
         pub fn new () -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             let self_rc = sp :: VRc :: new (_self) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = sp :: Rc :: new (SharedGlobals :: new (sp :: VRc :: downgrade (& self_dyn_rc))) ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ;
             core :: result :: Result :: Ok (self_rc) }
         fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             10usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 4u32 , children_index : 3u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 0u32 , parent_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 7u32 , parent_index : 1u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 8u32 , parent_index : 1u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 8u32 , parent_index : 1u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 9u32 , parent_index : 1u32 , item_array_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 8u32 , parent_index : 3u32 , item_array_index : 6u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 1u32 , parent_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 10u32 , parent_index : 6u32 , item_array_index : 7u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerApp , sp :: ItemVTable , sp :: AllowPin > ;
             8usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#root_42 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#rectangle_43 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#label_46 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#navigation_47 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#empty_55 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 * & InnerSideBar_root_42 :: FIELD_OFFSETS . r#fs_44 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#sidebar_3 }
             + {
                 InnerSideBar_root_42 :: FIELD_OFFSETS . r#bottom_56 }
             + {
                 * & InnerVerticalBox_root_41 :: FIELD_OFFSETS . r#root_41 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerApp) ;
         }
     ;
     impl sp :: PinnedDrop for InnerApp {
         fn drop (self : core :: pin :: Pin < & mut InnerApp >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerApp {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerApp > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
                 _self . visit_dynamic_children (dyn_index , order , visitor) }
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             match & self . get_item_tree () . as_slice () [index as usize] {
                 sp :: ItemTreeNode :: Item {
                     item_array_index , .. }
                 => {
                     Self :: item_array () [* item_array_index as usize] . apply_pin (self) }
                 sp :: ItemTreeNode :: DynamicTree {
                     .. }
                 => panic ! ("get_item_ref called on dynamic tree") , }
             }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: IndexRange {
             self . subtree_range (index) }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             self . subtree_component (index , subtree_index , result) ;
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             self . index_property () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             false }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             self . layout_info (orientation) }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             self . item_geometry (index) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             self . accessible_role (index) }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             if let Some (r) = self . accessible_string_property (index , what) {
                 * result = r ;
                 true }
             else {
                 false }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             self . accessibility_action (index , action) ;
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             self . supported_accessibility_actions (index) }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         }
     pub struct r#App (sp :: VRc < sp :: ItemTreeVTable , InnerApp >) ;
     impl r#App {
         pub fn new () -> core :: result :: Result < Self , slint :: PlatformError > {
             let inner = InnerApp :: new () ? ;
             inner . globals . get () . unwrap () . init () ;
             InnerApp :: user_init (sp :: VRc :: map (inner . clone () , | x | x)) ;
             core :: result :: Result :: Ok (Self (inner)) }
         }
     impl From < r#App > for sp :: VRc < sp :: ItemTreeVTable , InnerApp > {
         fn from (value : r#App) -> Self {
             value . 0 }
         }
     impl slint :: ComponentHandle for r#App {
         type Inner = InnerApp ;
         fn as_weak (& self) -> slint :: Weak < Self > {
             slint :: Weak :: new (& self . 0) }
         fn clone_strong (& self) -> Self {
             Self (self . 0 . clone ()) }
         fn from_inner (inner : sp :: VRc < sp :: ItemTreeVTable , InnerApp >) -> Self {
             Self (inner) }
         fn run (& self) -> core :: result :: Result < () , slint :: PlatformError > {
             self . show () ? ;
             slint :: run_event_loop () ? ;
             self . hide () ? ;
             core :: result :: Result :: Ok (()) }
         fn show (& self) -> core :: result :: Result < () , slint :: PlatformError > {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () ? . window () . show () }
         fn hide (& self) -> core :: result :: Result < () , slint :: PlatformError > {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () ? . window () . hide () }
         fn window (& self) -> & slint :: Window {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () . unwrap () . window () }
         fn global < 'a , T : slint :: Global < 'a , Self >> (& 'a self) -> T {
             T :: get (& self) }
         }
     struct SharedGlobals {
         global_ColorSchemeSelector_128 : :: core :: pin :: Pin < sp :: Rc < InnerColorSchemeSelector_128 >> , global_FluentPalette_129 : :: core :: pin :: Pin < sp :: Rc < InnerFluentPalette_129 >> , window_adapter : sp :: OnceCell < sp :: WindowAdapterRc > , root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable > , }
     impl SharedGlobals {
         fn new (root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable >) -> Self {
             Self {
                 global_ColorSchemeSelector_128 : InnerColorSchemeSelector_128 :: new () , global_FluentPalette_129 : InnerFluentPalette_129 :: new () , window_adapter : :: core :: default :: Default :: default () , root_item_tree_weak , }
             }
         fn init (self : & sp :: Rc < Self >) {
             self . global_ColorSchemeSelector_128 . clone () . init (self) ;
             self . global_FluentPalette_129 . clone () . init (self) ;
             }
         fn window_adapter_impl (& self) -> sp :: Rc < dyn sp :: WindowAdapter > {
             sp :: Rc :: clone (self . window_adapter_ref () . unwrap ()) }
         fn window_adapter_ref (& self) -> sp :: Result < & sp :: Rc < dyn sp :: WindowAdapter > , slint :: PlatformError > {
             self . window_adapter . get_or_try_init (|| {
                 let adapter = slint :: private_unstable_api :: create_window_adapter () ? ;
                 let root_rc = self . root_item_tree_weak . upgrade () . unwrap () ;
                 sp :: WindowInner :: from_pub (adapter . window ()) . set_component (& root_rc) ;
                 core :: result :: Result :: Ok (adapter) }
            ) }
         fn maybe_window_adapter_impl (& self) -> sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> {
             self . window_adapter . get () . cloned () }
         }
     static SLINT_EMBEDDED_RESOURCE_1 : & 'static [u8] = b"<svg width=\"8\" height=\"6\" viewBox=\"0 0 8 6\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 1C0 0.864583 0.0260417 0.735677 0.078125 0.613281C0.130208 0.490885 0.200521 0.385417 0.289062 0.296875C0.380208 0.205729 0.485677 0.134115 0.605469 0.0820312C0.72526 0.0273438 0.854167 0 0.992188 0H7.01172C7.14714 0 7.27474 0.0260417 7.39453 0.078125C7.51693 0.130208 7.6224 0.201823 7.71094 0.292969C7.79948 0.384115 7.86979 0.490885 7.92188 0.613281C7.97396 0.733073 8 0.860677 8 0.996094C8 1.10547 7.98438 1.20573 7.95312 1.29688C7.92448 1.38802 7.88021 1.47917 7.82031 1.57031L5.21875 5.35547C5.08073 5.55599 4.90365 5.71354 4.6875 5.82812C4.47396 5.94271 4.24479 6 4 6C3.75521 6 3.52474 5.94271 3.30859 5.82812C3.09505 5.71354 2.91927 5.55599 2.78125 5.35547L0.179688 1.57031C0.119792 1.48177 0.0742188 1.39193 0.0429688 1.30078C0.0143229 1.20964 0 1.10938 0 1Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_3 : & 'static [u8] = b"<svg width=\"8\" height=\"6\" viewBox=\"0 0 8 6\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0.992188 6C0.854167 6 0.72526 5.97396 0.605469 5.92188C0.485677 5.86719 0.380208 5.79557 0.289062 5.70703C0.200521 5.61589 0.130208 5.51042 0.078125 5.39062C0.0260417 5.26823 0 5.13802 0 5C0 4.89062 0.0143229 4.79036 0.0429688 4.69922C0.0742188 4.60807 0.119792 4.51823 0.179688 4.42969L2.78125 0.644531C2.84896 0.545573 2.92839 0.458333 3.01953 0.382812C3.11068 0.307292 3.20833 0.244792 3.3125 0.195312C3.41927 0.143229 3.53125 0.104167 3.64844 0.078125C3.76562 0.0520833 3.88281 0.0390625 4 0.0390625C4.11719 0.0390625 4.23438 0.0520833 4.35156 0.078125C4.46875 0.104167 4.57943 0.143229 4.68359 0.195312C4.79036 0.244792 4.88932 0.307292 4.98047 0.382812C5.07161 0.458333 5.15104 0.545573 5.21875 0.644531L7.82031 4.42969C7.88021 4.51823 7.92448 4.60807 7.95312 4.69922C7.98438 4.79036 8 4.89062 8 5C8 5.13802 7.97396 5.26823 7.92188 5.39062C7.86979 5.51042 7.79948 5.61589 7.71094 5.70703C7.6224 5.79557 7.51693 5.86719 7.39453 5.92188C7.27474 5.97396 7.14714 6 7.01172 6H0.992188Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_6 : & 'static [u8] = :: core :: include_bytes ! ("E:\\Документи\\GitHub\\GoogleSearchHelper\\icons\\copy.png") ;
     static SLINT_EMBEDDED_RESOURCE_0 : & 'static [u8] = b"<svg width=\"6\" height=\"8\" viewBox=\"0 0 6 8\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 7.00781L0 0.992187C0 0.854167 0.0260417 0.72526 0.078125 0.605469C0.132812 0.485677 0.204427 0.38151 0.292969 0.292969C0.384115 0.201823 0.489583 0.130208 0.609375 0.078125C0.731771 0.0260417 0.861979 0 1 0C1.20573 0 1.39583 0.0598958 1.57031 0.179687L5.35547 2.78125C5.55859 2.92187 5.71615 3.09896 5.82813 3.3125C5.94271 3.52604 6 3.75521 6 4C6 4.24479 5.94271 4.47396 5.82813 4.6875C5.71615 4.90104 5.55859 5.07812 5.35547 5.21875L1.57031 7.82031C1.39583 7.9401 1.20573 8 1 8C0.861979 8 0.731771 7.97396 0.609375 7.92188C0.489583 7.86979 0.384115 7.79948 0.292969 7.71094C0.204427 7.61979 0.132813 7.51432 0.078125 7.39453C0.0260417 7.27474 0 7.14583 0 7.00781Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_5 : & 'static [u8] = b"<svg width=\"11\" height=\"8\" viewBox=\"0 0 11 8\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0.00195312 3.99805C0.00195312 3.86133 0.0507812 3.74414 0.148438 3.64648C0.246094 3.54883 0.363281 3.5 0.5 3.5C0.636719 3.5 0.753906 3.54883 0.851562 3.64648L3.5 6.29492L9.14844 0.646484C9.24609 0.548828 9.36328 0.5 9.5 0.5C9.57031 0.5 9.63477 0.513672 9.69336 0.541016C9.75586 0.564453 9.80859 0.599609 9.85156 0.646484C9.89844 0.689453 9.93555 0.742187 9.96289 0.804688C9.99023 0.863281 10.0039 0.927734 10.0039 0.998047C10.0039 1.13477 9.95312 1.25391 9.85156 1.35547L3.85156 7.35547C3.75391 7.45312 3.63672 7.50195 3.5 7.50195C3.36328 7.50195 3.24609 7.45312 3.14844 7.35547L0.148438 4.35547C0.0507812 4.25781 0.00195312 4.13867 0.00195312 3.99805Z\" fill=\"white\"/>\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_2 : & 'static [u8] = b"<svg width=\"6\" height=\"8\" viewBox=\"0 0 6 8\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 4C0 3.75521 0.0572917 3.52604 0.171875 3.3125C0.286458 3.09635 0.44401 2.91927 0.644531 2.78125L4.42969 0.179687C4.51823 0.119792 4.60807 0.0755208 4.69922 0.046875C4.79036 0.015625 4.89062 0 5 0C5.13542 0 5.26432 0.0260417 5.38672 0.078125C5.50911 0.130208 5.61458 0.201823 5.70312 0.292969C5.79427 0.38151 5.86589 0.485677 5.91797 0.605469C5.97266 0.72526 6 0.854167 6 0.992187L6 7.00781C6 7.14583 5.97266 7.27474 5.91797 7.39453C5.86589 7.51432 5.79427 7.61979 5.70313 7.71094C5.61458 7.79948 5.50911 7.86979 5.38672 7.92187C5.26432 7.97396 5.13542 8 5 8C4.79427 8 4.60417 7.9401 4.42969 7.82031L0.644531 5.21875C0.44401 5.08073 0.286458 4.90495 0.171875 4.69141C0.0572917 4.47526 0 4.24479 0 4Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_4 : & 'static [u8] = b"<svg width=\"12\" height=\"12\" viewBox=\"0 0 12 12\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M11.8527 0.645818C12.0484 0.840732 12.0489 1.15731 11.854 1.35292L6.38902 6.83741C6.17408 7.05312 5.82477 7.05312 5.60982 6.83741L0.14484 1.35292C-0.0500734 1.15731 -0.0495088 0.840731 0.1461 0.645817C0.34171 0.450903 0.658292 0.451467 0.853206 0.647077L5.99942 5.81166L11.1456 0.647077C11.3406 0.451468 11.6571 0.450904 11.8527 0.645818Z\" fill=\"white\" fill-opacity=\"0.786\" />\n</svg>\n" ;
     const _THE_SAME_VERSION_MUST_BE_USED_FOR_THE_COMPILER_AND_THE_RUNTIME : slint :: VersionCheck_1_8_0 = slint :: VersionCheck_1_8_0 ;
     }
 # [allow (unused_imports)] pub use slint_generatedApp :: {
     r#App , r#TextStyle , }
 ;
 # [allow (unused_imports)] pub use slint :: {
     ComponentHandle as _ , Global as _ , ModelExt as _ }
 ;
