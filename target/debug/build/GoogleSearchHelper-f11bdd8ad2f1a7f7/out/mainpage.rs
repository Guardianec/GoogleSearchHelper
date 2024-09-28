# [allow (non_snake_case , non_camel_case_types)] # [allow (unused_braces , unused_parens)] # [allow (clippy :: all)] mod slint_generatedApp {
     use slint :: private_unstable_api :: re_exports as sp ;
     # [allow (unused_imports)] use sp :: {
         RepeatedItemTree as _ , ModelExt as _ , Model as _ , Float as _ }
     ;
     # [derive (Default , PartialEq , Debug , Clone)] pub struct r#TextStyle {
         pub r#font_size : f32 , pub r#font_weight : i32 }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] struct InnerColorSchemeSelector_69 {
         r#color_scheme : sp :: Property < sp :: r#ColorScheme > , globals : sp :: OnceCell < sp :: Weak < SharedGlobals >> , }
     impl InnerColorSchemeSelector_69 {
         fn new () -> :: core :: pin :: Pin < sp :: Rc < Self >> {
             sp :: Rc :: pin (Self :: default ()) }
         fn init (self : :: core :: pin :: Pin < sp :: Rc < Self >> , globals : & sp :: Rc < SharedGlobals >) {
             # ! [allow (unused)] self . globals . set (sp :: Rc :: downgrade (globals)) ;
             let self_rc = self ;
             let _self = self_rc . as_ref () ;
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerColorSchemeSelector_69 :: FIELD_OFFSETS . r#color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . upgrade () . unwrap () . window_adapter_impl ()) . window ()) . color_scheme ()) as _ }
                ) ;
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] struct InnerFluentPalette_70 {
         r#accent_control_border : sp :: Property < slint :: Brush > , r#color_scheme : sp :: Property < sp :: r#ColorScheme > , r#control_border : sp :: Property < slint :: Brush > , r#dark_color_scheme : sp :: Property < bool > , globals : sp :: OnceCell < sp :: Weak < SharedGlobals >> , }
     impl InnerFluentPalette_70 {
         fn new () -> :: core :: pin :: Pin < sp :: Rc < Self >> {
             sp :: Rc :: pin (Self :: default ()) }
         fn init (self : :: core :: pin :: Pin < sp :: Rc < Self >> , globals : & sp :: Rc < SharedGlobals >) {
             # ! [allow (unused)] self . globals . set (sp :: Rc :: downgrade (globals)) ;
             let self_rc = self ;
             let _self = self_rc . as_ref () ;
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#accent_control_border }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (if {
                         * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme }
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
                     * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (InnerColorSchemeSelector_69 :: FIELD_OFFSETS . r#color_scheme . apply_pin (_self . globals . get () . unwrap () . upgrade () . unwrap () . global_ColorSchemeSelector_69 . as_ref ()) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding ({
                     * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#control_border }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     (if {
                         * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme }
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
                     * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme }
                 . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_ref () ;
                     ({
                         let r#returned_expression6 = {
                             let r#tmp_FluentPalette_70_color_scheme = {
                                 * & InnerFluentPalette_70 :: FIELD_OFFSETS . r#color_scheme }
                             . apply_pin (_self) . get () ;
                             ;
                             {
                                 let r#return_check_merge8 = if ! ((r#tmp_FluentPalette_70_color_scheme . clone ()) == (sp :: r#ColorScheme :: r#Unknown)) {
                                     ((true , false ,)) as _ }
                                 else {
                                     (false , {
                                         ((sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . upgrade () . unwrap () . window_adapter_impl ()) . window ()) . color_scheme ()) == (sp :: r#ColorScheme :: r#Dark)) }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge8 . clone ()) . 0 {
                                     ((false , {
                                         ((r#tmp_FluentPalette_70_color_scheme . clone ()) == (sp :: r#ColorScheme :: r#Dark)) }
                                     ,)) as _ }
                                 else {
                                     (false , (r#return_check_merge8 . clone ()) . 1 ,) }
                                 }
                             }
                         ;
                         ;
                         if (r#returned_expression6 . clone ()) . 0 {
                             (false) as _ }
                         else {
                             (r#returned_expression6 . clone ()) . 1 }
                         }
                    ) as _ }
                ) ;
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerButton_root_11 {
         r#root_11 : sp :: r#Empty , r#i_background_12 : sp :: r#BasicBorderRectangle , r#i_border_13 : sp :: r#BasicBorderRectangle , r#i_touch_area_19 : sp :: r#TouchArea , r#i_focus_scope_20 : sp :: r#FocusScope , r#root_11_accessible_role : sp :: Property < sp :: r#AccessibleRole > , r#root_11_checked : sp :: Property < bool > , r#root_11_colorize_icon : sp :: Property < bool > , r#root_11_has_focus : sp :: Property < bool > , r#root_11_height : sp :: Property < sp :: LogicalLength > , r#root_11_i_background_12_width : sp :: Property < sp :: LogicalLength > , r#root_11_i_layout_14_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_11_i_layout_14_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_11_i_layout_14_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_11_icon : sp :: Property < sp :: Image > , r#root_11_state : sp :: Property < i32 > , r#root_11_text_color : sp :: Property < slint :: Brush > , r#root_11_width : sp :: Property < sp :: LogicalLength > , r#root_11_x : sp :: Property < sp :: LogicalLength > , r#root_11_y : sp :: Property < sp :: LogicalLength > , r#root_11_accessible_action_default : sp :: Callback < () , () > , r#root_11_clicked : sp :: Callback < () , () > , repeater0 : sp :: Repeater < InnerComponent_image_15 > , repeater1 : sp :: Repeater < InnerComponent_text_17 > , repeater2 : sp :: Repeater < InnerComponent_rectangle_21 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerButton_root_11 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerButton_root_11 {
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
                         let r#tmp_root_11_icon = ({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_icon }
                        ) . apply_pin (_self) . get () ;
                         ;
                         (((((r#tmp_root_11_icon . clone () . size ()) . r#width as f32) > ((0f64 as i32) as f32))) && ((((r#tmp_root_11_icon . clone () . size ()) . r#height as f32) > ((0f64 as i32) as f32)))) }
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
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_has_focus }
                    ) . apply_pin (_self) . get ()) && (({
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ())) as bool)) as _ }
                 }
            ) ;
             sp :: Property :: link_two_way (({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
             + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self)) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_action_default }
                ) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
            ) . apply_pin (_self) . set ({
                 (sp :: r#AccessibleRole :: r#Button) as sp :: r#AccessibleRole }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_has_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_background_12_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 2usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         r#repeated_indices [0usize * 2] = items_vec . len () as u32 ;
                         r#repeated_indices [0usize * 2 + 1] = internal_vec . len () as u32 ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_background_12_width }
                            ) . apply_pin (_self) . get () . get () as _ , r#spacing : 4f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Horizontal)) }
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len () + _self . repeater1 . len ()) ;
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
                        ) ;
                         let internal_vec = _self . repeater0 . instances_vec () ;
                         for sub_comp in & internal_vec {
                             items_vec . push (sub_comp . as_pin_ref () . box_layout_data (sp :: Orientation :: Vertical)) }
                         InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ! ({
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ((({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                         + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()) && (({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get ())) {
                             (2f64) as _ }
                         else {
                             if ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                                 (3f64) as _ }
                             else {
                                 if ({
                                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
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
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_text_color }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_11_state = ({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_11_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2281701375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_11_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (2147483648f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3019898879f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_root_11_state . clone () as f32) == (4f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                    )) as _ }
                                 else {
                                     if ({
                                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                    ) . apply_pin (_self) . get () {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_11_state = ({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_11_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (704643071f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (939524096f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_11_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (3428896255f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (3422576568f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (150994943f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_root_11_state . clone () as f32) == (3f64 as f32)) {
                                     (if ({
                                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                    ) . apply_pin (_self) . get () {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (3865103871f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (3858784184f64 as u32) }
                                        )) as _ }
                                     else {
                                         slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (2163866105f64 as u32) }
                                        ) }
                                    ) as _ }
                                 else {
                                     if ((r#tmp_root_11_state . clone () as f32) == (4f64 as f32)) {
                                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                             (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                                         else {
                                             sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                                        )) as _ }
                                     else {
                                         if false {
                                             (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                                 (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                                             else {
                                                 sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                                            )) as _ }
                                         else {
                                             slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_11_state = ({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_11_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32))) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_root_11_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 if ((r#tmp_root_11_state . clone () as f32) == (4f64 as f32)) {
                                     (InnerFluentPalette_70 :: FIELD_OFFSETS . r#accent_control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get ()) as _ }
                                 else {
                                     if false {
                                         (InnerFluentPalette_70 :: FIELD_OFFSETS . r#accent_control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get ()) as _ }
                                     else {
                                         InnerFluentPalette_70 :: FIELD_OFFSETS . r#control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () }
                                     }
                                 }
                             }
                         }
                    ) as _ }
                ) ;
                 }
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if false {
                                 ({
                                     ({
                                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                    ) . apply_pin (_self) . set (! ({
                                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
                                    ) . apply_pin (_self) . get () as _) }
                                ) ;
                                 }
                             else {
                                 {
                                     }
                                 }
                             ;
                             ({
                                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_clicked }
                            ) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (true) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression0 = {
                                 let r#return_check_merge0 = if ! (((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from (" ")))) || ((((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\n"))))) {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         ({
                                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) . call (& ()) ;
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
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 1u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater1 . visit (order , visitor) }
                 2u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_21 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_h }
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
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layoutinfo_v }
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
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 1u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater1 . range ()) }
                 2u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_21 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater2 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_image_15 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 1u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater1 . apply_pin (_self) . ensure_updated (|| InnerComponent_text_17 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     if let Some (instance) = _self . repeater1 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 2u32 => {
                     InnerButton_root_11 :: FIELD_OFFSETS . repeater2 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_21 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
                ) . apply_pin (_self) . get () , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (0u32 , sp :: AccessibleStringProperty :: r#Checkable) => sp :: Some (if false {
                     (sp :: SharedString :: from ("true")) as _ }
                 else {
                     sp :: SharedString :: from ("false") }
                ) , (0u32 , sp :: AccessibleStringProperty :: r#Checked) => sp :: Some (if ({
                     * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_checked }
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
                         * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_action_default }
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
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_image_15 {
         r#image_15 : sp :: r#ImageItem , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_image_15 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_image_15 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 let _ = (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_icon) . apply_pin (x . as_pin_ref ()))) . map (| x | sp :: Property :: link_two_way (({
                     * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , x)) ;
                 }
             ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_colorize_icon) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () {
                         ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_text_color) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
                     else {
                         slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (0f64 as u32)) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set ({
                 (sp :: r#ImageFit :: r#Contain) as sp :: r#ImageFit }
            ) ;
             ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (20f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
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
                         * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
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
                     * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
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
                 0u32 => ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord , 20f64 as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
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
     impl InnerComponent_image_15 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_image_15 , sp :: ItemVTable , sp :: AllowPin > ;
             1usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_image_15 :: FIELD_OFFSETS . r#image_15 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_image_15) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_image_15 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_image_15 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_image_15 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_image_15 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_image_15 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_image_15 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_text_17 {
         r#text_17 : sp :: r#SimpleText , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_text_17 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_text_17 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_text_color) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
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
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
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
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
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
                 0u32 => ((((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (5f64 as f64)) as f64) - (5f64 as f64)) as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [3usize] as usize) + 0f64 as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_i_layout_14_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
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
     impl InnerComponent_text_17 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_text_17 , sp :: ItemVTable , sp :: AllowPin > ;
             1usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_text_17 :: FIELD_OFFSETS . r#text_17 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_text_17) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_text_17 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_text_17 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_text_17 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_text_17 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_text_17 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_text_17 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_21 {
         r#rectangle_21 : sp :: r#BasicBorderRectangle , r#rectangle_22 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_21 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_21 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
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
                     * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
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
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (((_self . parent . upgrade () . as_ref () . map (| x | (InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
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
     impl InnerComponent_rectangle_21 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerButton_root_11 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_21 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_21 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_21 :: FIELD_OFFSETS . r#rectangle_22 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_21) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_21 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_21 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_21 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_21 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_21 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_21 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerComboBoxBase_root_24 {
         r#root_24 : sp :: r#Empty , r#i_focus_scope_25 : sp :: r#FocusScope , r#i_touch_area_26 : sp :: r#TouchArea , r#root_24_current_index : sp :: Property < i32 > , r#root_24_current_value : sp :: Property < sp :: SharedString > , r#root_24_has_focus : sp :: Property < bool > , r#root_24_height : sp :: Property < sp :: LogicalLength > , r#root_24_model : sp :: Property < sp :: ModelRc < sp :: SharedString > > , r#root_24_width : sp :: Property < sp :: LogicalLength > , r#root_24_selected : sp :: Callback < (sp :: SharedString ,) , () > , r#root_24_show_popup : sp :: Callback < () , () > , change_tracker0 : sp :: ChangeTracker , change_tracker1 : sp :: ChangeTracker , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComboBoxBase_root_24 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComboBoxBase_root_24 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             ({
                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
            ) . apply_pin (_self) . set ({
                 ((0f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (match & ({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
                    ) . apply_pin (_self) . get () {
                         x => {
                             let index = (({
                                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                            ) . apply_pin (_self) . get ()) as usize ;
                             x . row_data_tracked (index) . unwrap_or_default () }
                         }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_has_focus }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#has_focus) . apply_pin (_self) . get ()) && (({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (true) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#key_pressed) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression3 = {
                                 let r#return_check_merge4 = if ! ! ({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                                 + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                                     ((true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (false , {
                                         sp :: r#EventResult :: r#Reject }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge4 . clone ()) . 0 {
                                     ({
                                         let r#return_check_merge3 = if (((args . 0 . clone ()) . r#text) == (sp :: SharedString :: from ("\u{f700}"))) {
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
                                                                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_show_popup }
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
                                         if (r#return_check_merge3 . clone ()) . 0 {
                                             ((false , {
                                                 sp :: r#EventResult :: r#Reject }
                                             ,)) as _ }
                                         else {
                                             (false , (r#return_check_merge3 . clone ()) . 1 ,) }
                                         }
                                    ) as _ }
                                 else {
                                     (false , (r#return_check_merge4 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression3 . clone ()) . 0 {
                                 (sp :: r#EventResult :: r#Reject) as _ }
                             else {
                                 (r#returned_expression3 . clone ()) . 1 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . set_focus_item (& sp :: ItemRc :: new (sp :: VRcMapped :: origin (& _self . self_weak . get () . unwrap () . upgrade () . unwrap ()) , _self . tree_index_of_first_child . get () + 1u32 - 1) , true) ;
                             ({
                                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_show_popup }
                            ) . apply_pin (_self) . call (& ()) }
                        ) ;
                         }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#scroll_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression4 = {
                                 let r#return_check_merge6 = if ! (((args . 0 . clone ()) . r#delta_y as f32) < (- 2f64 as f32)) {
                                     ((sp :: r#EventResult :: r#Reject , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , {
                                         _self . r#fn_move_selection_down () ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,) }
                                 ;
                                 ;
                                 if (r#return_check_merge6 . clone ()) . 1 {
                                     ({
                                         let r#return_check_merge5 = if ! (((args . 0 . clone ()) . r#delta_y as f32) > (2f64 as f32)) {
                                             ((sp :: r#EventResult :: r#Reject , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                         else {
                                             (sp :: r#EventResult :: r#Reject , false , {
                                                 _self . r#fn_move_selection_up () ;
                                                 sp :: r#EventResult :: r#Accept }
                                             ,) }
                                         ;
                                         ;
                                         if (r#return_check_merge5 . clone ()) . 1 {
                                             (({
                                                 sp :: r#EventResult :: r#Reject }
                                             , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                         else {
                                             (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge5 . clone ()) . 2 ,) }
                                         }
                                    ) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge6 . clone ()) . 2 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression4 . clone ()) . 1 {
                                 ((r#returned_expression4 . clone ()) . 0) as _ }
                             else {
                                 (r#returned_expression4 . clone ()) . 2 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             ({
                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
             # [allow (dead_code , unused)] _self . change_tracker0 . init (self_weak , move | self_weak | {
                 let self_rc = self_weak . upgrade () . unwrap () ;
                 let _self = self_rc . as_pin_ref () ;
                 ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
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
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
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
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24 }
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
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_width }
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
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                ) . apply_pin (_self) . get () as f64) + (1f64 as f64)) as f32) . min ((((match & ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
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
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                ) . apply_pin (_self) . get () as f64) - (1f64 as f64)) as f32) . max ((0f64 as f32)) as i32) as _) }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_reset_current (self : :: core :: pin :: Pin < & Self > ,) -> () {
             let _self = self ;
             let args = () ;
             ({
                 ({
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                ) . apply_pin (_self) . set ((0f64 as i32) as _) }
            ) ;
             }
         # [allow (dead_code , unused)] pub fn r#fn_select (self : :: core :: pin :: Pin < & Self > , arg_0 : i32 ,) -> () {
             let _self = self ;
             let args = (arg_0 ,) ;
             ({
                 let r#returned_expression1 = {
                     let r#return_check_merge1 = if ! ! ({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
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
                     if (r#return_check_merge1 . clone ()) . 0 {
                         ({
                             {
                                 ({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                                ) . apply_pin (_self) . set (args . 0 . clone () as _) ;
                                 if ((({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                                ) . apply_pin (_self) . get ()) != (match & ({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
                                ) . apply_pin (_self) . get () {
                                     x => {
                                         let index = (({
                                             * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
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
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_selected }
                                ) . apply_pin (_self) . call (& (({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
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
                 if (r#returned_expression1 . clone ()) . 0 {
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
                 let r#returned_expression2 = {
                     let r#return_check_merge2 = if ! ((((({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                    ) . apply_pin (_self) . get () as f32) < ((0f64 as i32) as f32))) || (((({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
                    ) . apply_pin (_self) . get () as f32) >= (match & ({
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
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
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                                ) . apply_pin (_self) . set (sp :: SharedString :: from ("") as _) }
                             ;
                             (false ,) }
                         }
                     ;
                     ;
                     if (r#return_check_merge2 . clone ()) . 0 {
                         ({
                             {
                                 ({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                                ) . apply_pin (_self) . set (match & ({
                                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
                                ) . apply_pin (_self) . get () {
                                     x => {
                                         let index = (({
                                             * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index }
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
                 if (r#returned_expression2 . clone ()) . 0 {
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
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerScrollBar_root_27 {
         r#root_27 : sp :: r#BasicBorderRectangle , r#thumb_28 : sp :: r#BasicBorderRectangle , r#touch_area_29 : sp :: r#TouchArea , r#up_scroll_button_opacity_30 : sp :: r#Opacity , r#up_scroll_button_31 : sp :: r#TouchArea , r#icon_opacity_32 : sp :: r#Opacity , r#icon_33 : sp :: r#ImageItem , r#down_scroll_button_opacity_34 : sp :: r#Opacity , r#down_scroll_button_35 : sp :: r#TouchArea , r#icon_opacity_36 : sp :: r#Opacity , r#icon_37 : sp :: r#ImageItem , r#root_27_down_scroll_button_35_icon : sp :: Property < sp :: Image > , r#root_27_down_scroll_button_35_state : sp :: Property < i32 > , r#root_27_height : sp :: Property < sp :: LogicalLength > , r#root_27_horizontal : sp :: Property < bool > , r#root_27_maximum : sp :: Property < sp :: LogicalLength > , r#root_27_page_size : sp :: Property < sp :: LogicalLength > , r#root_27_size : sp :: Property < sp :: LogicalLength > , r#root_27_state : sp :: Property < i32 > , r#root_27_thumb_28_height : sp :: Property < sp :: LogicalLength > , r#root_27_thumb_28_width : sp :: Property < sp :: LogicalLength > , r#root_27_touch_area_29_pressed_value : sp :: Property < sp :: LogicalLength > , r#root_27_track_size : sp :: Property < sp :: LogicalLength > , r#root_27_up_scroll_button_31_icon : sp :: Property < sp :: Image > , r#root_27_up_scroll_button_31_state : sp :: Property < i32 > , r#root_27_value : sp :: Property < sp :: LogicalLength > , r#root_27_width : sp :: Property < sp :: LogicalLength > , r#root_27_x : sp :: Property < sp :: LogicalLength > , r#root_27_y : sp :: Property < sp :: LogicalLength > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerScrollBar_root_27 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerScrollBar_root_27 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_down_scroll_button_35_icon }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_0 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_1 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_down_scroll_button_35_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_state }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get ()) || (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get ()))) || (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_size }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         {
                             let r#tmp_root_27_maximum = ({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                            ) . apply_pin (_self) . get () . get () ;
                             ;
                             ((if ((r#tmp_root_27_maximum . clone () as f32) <= (((0f64 as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) as f32)) {
                                 (0f64) as _ }
                             else {
                                 {
                                     let r#tmp_root_27_page_size = ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_page_size }
                                    ) . apply_pin (_self) . get () . get () ;
                                     ;
                                     (((16f64 as sp :: Coord) . max ((((({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                                    ) . apply_pin (_self) . get () . get () as f64) * (((r#tmp_root_27_page_size . clone () as f64) / (((r#tmp_root_27_maximum . clone () as f64) + (r#tmp_root_27_page_size . clone () as f64)) as f64)) as f64)) as sp :: Coord)) as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ! ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_size }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         {
                             let r#tmp_root_27_maximum = ({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                            ) . apply_pin (_self) . get () . get () ;
                             ;
                             ((if ((r#tmp_root_27_maximum . clone () as f32) <= (((0f64 as f64) / (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) as f32)) {
                                 (0f64) as _ }
                             else {
                                 {
                                     let r#tmp_root_27_page_size = ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_page_size }
                                    ) . apply_pin (_self) . get () . get () ;
                                     ;
                                     (((16f64 as sp :: Coord) . max ((((((({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                                    ) . apply_pin (_self) . get () . get () as f64) * (r#tmp_root_27_page_size . clone () as f64)) as f64) / (((r#tmp_root_27_maximum . clone () as f64) + (r#tmp_root_27_page_size . clone () as f64)) as f64)) as sp :: Coord)) as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . scale_factor () as f64)) }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (((({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                        ) . apply_pin (_self) . get () . get () as f64) - (32f64 as f64))) as _ }
                     else {
                         ((({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                        ) . apply_pin (_self) . get () . get () as f64) - (32f64 as f64)) }
                     as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_up_scroll_button_31_icon }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_2 . into () , sp :: Slice :: from_slice (b"svg"))) as _ }
                     else {
                         sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_3 . into () , sp :: Slice :: from_slice (b"svg")) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_up_scroll_button_31_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                    )) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                    ) . apply_pin (_self) . get () {
                         (({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
                        ) . apply_pin (_self) . get () . get ()) as _ }
                     else {
                         ({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                        ) . apply_pin (_self) . get () . get () }
                     as f64) / (2f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#moved) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if ((true) && (({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                             + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get ())) {
                                 ({
                                     ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                                    ) . apply_pin (_self) . set (sp :: LogicalLength :: new (- (0f64 as sp :: Coord) . max (((({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . min ((((({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_touch_area_29_pressed_value }
                                    ) . apply_pin (_self) . get () . get () as f64) + (if ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                                    ) . apply_pin (_self) . get () {
                                         (((((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_x) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed_x) . apply_pin (_self) . get () . get () as f64)) as f64) * (((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                                        ) . apply_pin (_self) . get () . get () as f64) / (((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                                        ) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                                        ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64))) as _ }
                                     else {
                                         ((((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_y) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed_y) . apply_pin (_self) . get () . get () as f64)) as f64) * (((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                                        ) . apply_pin (_self) . get () . get () as f64) / (((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                                        ) . apply_pin (_self) . get () . get () as f64) - (({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#pointer_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             if (((((args . 0 . clone ()) . r#button) == (sp :: r#PointerEventButton :: r#Left))) && ((((args . 0 . clone ()) . r#kind) == (sp :: r#PointerEventKind :: r#Down)))) {
                                 ({
                                     ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_touch_area_29_pressed_value }
                                    ) . apply_pin (_self) . set (sp :: LogicalLength :: new (- ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#scroll_event) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             let r#returned_expression5 = {
                                 let r#return_check_merge7 = if ((({
                                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                                ) . apply_pin (_self) . get ()) && ((((args . 0 . clone ()) . r#delta_x as f32) != (0f64 as f32)))) {
                                     ((false , {
                                         ({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                                        ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                                        ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((0f64 as sp :: Coord) . min ((((({
                                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                                        ) . apply_pin (_self) . get () . get () as f64) + ((args . 0 . clone ()) . r#delta_x as f64)) as sp :: Coord)) as sp :: Coord)) as sp :: Coord) as _) ;
                                         sp :: r#EventResult :: r#Accept }
                                     ,)) as _ }
                                 else {
                                     if ! ((! ({
                                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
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
                                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                                            ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((0f64 as sp :: Coord) . min ((((({
                                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                                            ) . apply_pin (_self) . get () . get () as f64) + ((args . 0 . clone ()) . r#delta_y as f64)) as sp :: Coord)) as sp :: Coord)) as sp :: Coord) as _) ;
                                             sp :: r#EventResult :: r#Accept }
                                         ,) }
                                     }
                                 ;
                                 ;
                                 if (r#return_check_merge7 . clone ()) . 0 {
                                     (({
                                         sp :: r#EventResult :: r#Reject }
                                     , true , sp :: r#EventResult :: r#Reject ,)) as _ }
                                 else {
                                     (sp :: r#EventResult :: r#Reject , false , (r#return_check_merge7 . clone ()) . 1 ,) }
                                 }
                             ;
                             ;
                             if (r#returned_expression5 . clone ()) . 1 {
                                 ((r#returned_expression5 . clone ()) . 0) as _ }
                             else {
                                 (r#returned_expression5 . clone ()) . 2 }
                             }
                        ) as _ }
                     }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_opacity_30 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (1f64) as _ }
                     else {
                         0f64 }
                    ) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((0f64 as sp :: Coord) . min ((((({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                            ) . apply_pin (_self) . get () . get () as f64) + (10f64 as f64)) as sp :: Coord)) as sp :: Coord) as _) }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_32 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_up_scroll_button_31_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#image_implicit_size = ({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_up_scroll_button_31_icon }
                        ) . apply_pin (_self) . get () . size () ;
                         ;
                         (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                     as f64) * (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                     + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_up_scroll_button_31_state }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_opacity_34 }
                 + sp :: r#Opacity :: FIELD_OFFSETS . r#opacity) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_state }
                    ) . apply_pin (_self) . get () as f32) == (1f64 as f32)) {
                         (1f64) as _ }
                     else {
                         0f64 }
                    ) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             ({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                            ) . apply_pin (_self) . set (sp :: LogicalLength :: new ((- ({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                            ) . apply_pin (_self) . get () . get () as sp :: Coord) . max ((((({
                                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                            ) . apply_pin (_self) . get () . get () as f64) - (10f64 as f64)) as sp :: Coord)) as sp :: Coord) as _) }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_36 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_down_scroll_button_35_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#image_implicit_size = ({
                             * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_down_scroll_button_35_icon }
                        ) . apply_pin (_self) . get () . size () ;
                         ;
                         (((r#image_implicit_size . clone ()) . r#height as f64) / ((r#image_implicit_size . clone ()) . r#width as f64)) }
                     as f64) * (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                     + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (if ((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_down_scroll_button_35_state }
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
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#mouse_cursor) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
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
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_y }
                ) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 1u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                    ) . apply_pin (_self) . get () . get () as f64))) as _ }
                 else {
                     ((16f64 as f64) + (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                    ) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64) * (((- ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                    ) . apply_pin (_self) . get () . get () as f64) / (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64)) }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
                    ) . apply_pin (_self) . get () . get () as f64))) as _ }
                 else {
                     ((16f64 as f64) + (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_track_size }
                    ) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_thumb_28_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64) * (((- ({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
                    ) . apply_pin (_self) . get () . get () as f64) / (({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                    ) . apply_pin (_self) . get () . get () as f64)) as f64)) as f64)) }
                 as sp :: Coord ,) , 2u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     4f64 }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     4f64 }
                 as sp :: Coord ,) , 4u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , if ! ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     ((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) - (4f64 as f64)) }
                 as sp :: Coord , if ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
                ) . apply_pin (_self) . get () {
                     (((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) / (2f64 as f64))) as _ }
                 else {
                     ((((({
                         * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (8f64 as f64)) as f64) - (4f64 as f64)) }
                 as sp :: Coord ,) , 5u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 7u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 8u32 => (8f64 as sp :: Coord , 8f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 9u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((8f64 as f64) - (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 10u32 => (({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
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
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin] pub struct InnerComboBox_root_38 {
         r#root_38 : sp :: r#Empty , r#background_40 : sp :: r#BasicBorderRectangle , r#text_42 : sp :: r#SimpleText , r#icon_43 : sp :: r#ImageItem , r#base_39 : InnerComboBoxBase_root_24 , r#root_38_background_40_width : sp :: Property < sp :: LogicalLength > , r#root_38_height : sp :: Property < sp :: LogicalLength > , r#root_38_layout_41_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_38_layout_41_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_38_layout_41_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_38_state : sp :: Property < i32 > , r#root_38_width : sp :: Property < sp :: LogicalLength > , r#root_38_x : sp :: Property < sp :: LogicalLength > , repeater0 : sp :: Repeater < InnerComponent_rectangle_44 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComboBox_root_38 >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComboBox_root_38 {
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
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + {
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_has_focus }
                    ) . apply_pin (_self) . get ()) && (({
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + {
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get ())) as bool)) as _ }
                 }
            ) ;
             InnerComboBoxBase_root_24 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#base_39 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 1u32 - 1 , tree_index_of_first_child + 4u32 - 1) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_background_40_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                         , {
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = {
                                 let r#layout_info = sp :: Item :: layout_info (({
                                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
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
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_background_40_width }
                        ) . apply_pin (_self) . get () . get () as _ , r#spacing : 8f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                        ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = {
                             let r#layout_info = sp :: Item :: layout_info (({
                                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                        ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                         the_struct }
                     , {
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ! ({
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + {
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
                     + sp :: r#FocusScope :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                         + {
                             * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             if ({
                                 InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                             + {
                                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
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
                     InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                 + {
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1f64 as f64) * (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                 + {
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_show_popup }
                ) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             {
                                 let popup_instance = InnerComponent_popup_47 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () ;
                                 let popup_instance_vrc = sp :: VRc :: map (popup_instance . clone () , | x | x) ;
                                 InnerComponent_popup_47 :: user_init (popup_instance_vrc . clone ()) ;
                                 let position = {
                                     let _self = popup_instance_vrc . as_pin_ref () ;
                                     {
                                         let mut the_struct = sp :: Point :: default () ;
                                         the_struct . r#x = ({
                                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_x }
                                        ) . apply_pin (_self) . get () . get () as _ ;
                                         the_struct . r#y = ({
                                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_y }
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
                     InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                 + {
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1f64 as f64) * (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_38_state = ({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_38_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1308228089f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_38_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (251658240f64 as u32) }
                                )) as _ }
                             else {
                                 if ((r#tmp_root_38_state . clone () as f32) == (3f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (2163866105f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_38_state = ({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_38_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_38_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (352321535f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 InnerFluentPalette_70 :: FIELD_OFFSETS . r#control_border . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () }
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
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (3f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_38_state = ({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_38_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_38_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Left) as sp :: r#TextHorizontalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + {
                         * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                    ) . apply_pin (_self) . get ()) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#colorize) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_root_38_state = ({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_root_38_state . clone () as f32) == (1f64 as f32)) {
                             (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                 (sp :: Color :: from_argb_encoded (1593835519f64 as u32)) as _ }
                             else {
                                 sp :: Color :: from_argb_encoded (1577058304f64 as u32) }
                            )) as _ }
                         else {
                             if ((r#tmp_root_38_state . clone () as f32) == (2f64 as f32)) {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (2332033023f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (1929379840f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
                 + sp :: r#ImageItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set ({
                 (sp :: r#ImageFit :: r#Contain) as sp :: r#ImageFit }
            ) ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_4 . into () , sp :: Slice :: from_slice (b"svg"))) as sp :: Image }
            ) ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (12f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_fit) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#image_rendering) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#source) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
             + sp :: r#ImageItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerComboBoxBase_root_24 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#base_39 }
             . apply_pin (x)) ,) ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComboBox_root_38 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_44 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (160f64 as sp :: Coord) . max (((({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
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
                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                             * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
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
                     InnerComboBox_root_38 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_44 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComboBox_root_38 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_44 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_x }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (((1f64 as f64) * (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord , ((1f64 as f64) * (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 12f64 as sp :: Coord , ({
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 2f64 as sp :: Coord ,) , 4u32 ..= 5u32 => return {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . item_geometry (index - 4u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 0u32 => sp :: r#AccessibleRole :: r#Combobox , 6u32 => sp :: r#AccessibleRole :: r#Text , 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessible_role (0) , 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessible_role (index - 4u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (6u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (({
                     InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                 + {
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_value }
                ) . apply_pin (_self) . get ()) , (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (4u32 ..= 5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessible_string_property (index - 4u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (1u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (4u32 ..= 5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . accessibility_action (index - 4u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 1u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 4u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 4u32 ..= 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#base_39 }
                 . apply_pin (_self) . item_element_infos (index - 4u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_popup_47 {
         r#popup_47 : sp :: r#WindowItem , r#_shadow_48 : sp :: r#BoxShadow , r#rectangle_49 : sp :: r#BasicBorderRectangle , r#rectangle_50 : sp :: r#BasicBorderRectangle , r#flickable_52 : sp :: r#Flickable , r#flickable_viewport_53 : sp :: r#Empty , r#vertical_bar_visibility_65 : sp :: r#Clip , r#horizontal_bar_visibility_67 : sp :: r#Clip , r#vertical_bar_66 : InnerScrollBar_root_27 , r#horizontal_bar_68 : InnerScrollBar_root_27 , r#popup_47_empty_51_visible_height : sp :: Property < sp :: LogicalLength > , r#popup_47_empty_51_visible_width : sp :: Property < sp :: LogicalLength > , r#popup_47_empty_54_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#popup_47_empty_54_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#popup_47_empty_54_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#popup_47_flickable_52_horizontal_stretch : sp :: Property < f32 > , r#popup_47_flickable_52_max_height : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_max_width : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_min_height : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_min_width : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_preferred_height : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_preferred_width : sp :: Property < sp :: LogicalLength > , r#popup_47_flickable_52_vertical_stretch : sp :: Property < f32 > , r#popup_47_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#popup_47_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#popup_47_rectangle_49_width : sp :: Property < sp :: LogicalLength > , r#popup_47_x : sp :: Property < sp :: LogicalLength > , r#popup_47_y : sp :: Property < sp :: LogicalLength > , repeater0 : sp :: Repeater < InnerComponent_empty_55 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_popup_47 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_popup_47 {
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
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default ()) as _ }
                 }
            ) ;
             InnerScrollBar_root_27 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 9u32 - 1 , tree_index_of_first_child + 10u32 - 1) ;
             InnerScrollBar_root_27 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 20u32 - 1 , tree_index_of_first_child + 21u32 - 1) ;
             sp :: Property :: link_two_way (({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
            ) . apply_pin (_self) , ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self)) ;
             sp :: Property :: link_two_way (({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_value }
            ) . apply_pin (_self) , ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self)) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                     + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_rectangle_49_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut r#repeated_indices = [0u32 ;
                         2 * 1usize] ;
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                             + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as _ , r#spacing : 0f64 as _ , }
                         as _ , r#repeated_indices . clone () as _) }
                    ) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                         InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| {
                             InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into () }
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
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_horizontal_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_max_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_max_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#max as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_min_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_min_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#min as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_preferred_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_preferred_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#preferred as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_vertical_stretch }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                    ) . apply_pin (_self) , sp :: Orientation :: Vertical , (& _self . globals . get () . unwrap () . window_adapter_impl ()))) . r#stretch) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((((6f64 as f32) . min ((match & (_self . parent . upgrade () . as_ref () . map (| x | ({
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () {
                         x => {
                             x . model_tracker () . track_row_count_changes () ;
                             x . row_count () as i32 }
                         }
                     as f32)) as i32) as f64) * (40f64 as f64)) as f64) + (8f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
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
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_max_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_min_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_preferred_width }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#stretch = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_horizontal_stretch }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ))))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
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
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_max_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#max_percent = 100f64 as _ ;
                         the_struct . r#min = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_min_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#min_percent = 0f64 as _ ;
                         the_struct . r#preferred = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_preferred_height }
                        ) . apply_pin (_self) . get () . get () as _ ;
                         the_struct . r#stretch = ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_flickable_52_vertical_stretch }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ))))))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_rectangle_49_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                     + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (- 4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#blur) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (16f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
                 + sp :: r#BoxShadow :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (1107296256f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (603979776f64 as u32) }
                    ) . color ()) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_y) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (8f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4281084972f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4293980400f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (855638016f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (251658240f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (7f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#interactive) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layoutinfo_v }
                    ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord) . max (((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layoutinfo_h }
                    ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
                 + sp :: r#Clip :: FIELD_OFFSETS . r#clip) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (! ((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as f32) > (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as f32))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
            ) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_page_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
                 + sp :: r#Clip :: FIELD_OFFSETS . r#clip) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (! ((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as f32) > (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as f32))) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (14f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_maximum }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as f64) - (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_page_size }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                    ) . apply_pin (_self) . get () . get () as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (0f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 + {
                     * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_y }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((((({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                    ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#always_on_top) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#default_font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#icon) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#no_frame) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#resize_border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#title) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#blur) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_x) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
             + sp :: r#BoxShadow :: FIELD_OFFSETS . r#offset_y) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
             + sp :: r#Flickable :: FIELD_OFFSETS . r#interactive) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_bottom_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_left_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_top_right_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
             + sp :: r#Clip :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_horizontal }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27_x }
            ) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerScrollBar_root_27 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
             . apply_pin (x)) ,) ;
             InnerScrollBar_root_27 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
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
                     InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     _self . repeater0 . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             # ! [allow (unused)] let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_layoutinfo_h }
                ) . apply_pin (_self) . get () , sp :: Orientation :: Vertical => ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_layoutinfo_v }
                ) . apply_pin (_self) . get () , }
             }
         fn subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_popup_47 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_empty_55 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 2u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
                 + sp :: r#WindowItem :: FIELD_OFFSETS . r#width) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 6u32 => (0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_height) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_x) . apply_pin (_self) . get () . get () as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                 + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_y) . apply_pin (_self) . get () . get () as sp :: Coord ,) , 9u32 => (({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 14f64 as sp :: Coord , ((((({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord , 0f64 as sp :: Coord ,) , 20u32 => (14f64 as sp :: Coord , ({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_width }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 0f64 as sp :: Coord , ((((({
                     * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_51_visible_height }
                ) . apply_pin (_self) . get () . get () as f64) + (0f64 as f64)) as f64) - (14f64 as f64)) as sp :: Coord ,) , 10u32 ..= 19u32 => return {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . item_geometry (index - 10u32 + 1) , 21u32 ..= 30u32 => return {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . item_geometry (index - 21u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessible_role (0) , 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessible_role (index - 10u32 + 1) , 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessible_role (0) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessible_role (index - 21u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (10u32 ..= 19u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessible_string_property (index - 10u32 + 1 , what) , (20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (21u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessible_string_property (index - 21u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (9u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (10u32 ..= 19u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . accessibility_action (index - 10u32 + 1 , action) , (20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (21u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . accessibility_action (index - 21u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 9u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 10u32 + 1) , 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 21u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 10u32 ..= 19u32 => {
                     * & Self :: FIELD_OFFSETS . r#vertical_bar_66 }
                 . apply_pin (_self) . item_element_infos (index - 10u32 + 1) , 21u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#horizontal_bar_68 }
                 . apply_pin (_self) . item_element_infos (index - 21u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_empty_55 {
         r#empty_55 : sp :: r#Empty , r#i_background_59 : sp :: r#BasicBorderRectangle , r#i_layout_60 : sp :: r#Empty , r#i_text_61 : sp :: r#ComplexText , r#i_selector_62 : sp :: r#BasicBorderRectangle , r#touch_area_63 : sp :: r#TouchArea , r#model_data : sp :: Property < sp :: SharedString > , r#model_index : sp :: Property < i32 > , r#empty_55_height : sp :: Property < sp :: LogicalLength > , r#empty_55_i_background_59_width : sp :: Property < sp :: LogicalLength > , r#empty_55_i_layout_60_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#empty_55_i_layout_60_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#empty_55_i_layout_60_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#empty_55_i_selector_62_height : sp :: Property < sp :: LogicalLength > , r#empty_55_is_selected : sp :: Property < bool > , r#empty_55_state : sp :: Property < i32 > , repeater0 : sp :: Repeater < InnerComponent_rectangle_56 > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_empty_55 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_47 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_empty_55 {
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                         let cache = x . get () ;
                         * cache . get ((cache [1usize] as usize) + ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
                        ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                    ) . unwrap_or_default () as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_background_59_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ((({
                         let r#tmp_empty_54_padding = 4f64 ;
                         ;
                         ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                             * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                         + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                     as f64) - (6f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                            ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) as _ ;
                             the_struct }
                        ]) as _ , r#padding : {
                             let mut the_struct = sp :: Padding :: default () ;
                             the_struct . r#begin = 16f64 as _ ;
                             the_struct . r#end = 16f64 as _ ;
                             the_struct }
                         as _ , r#size : ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_background_59_width }
                        ) . apply_pin (_self) . get () . get () as _ , r#spacing : 4f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_h }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_selector_62_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new ({
                         let r#tmp_empty_55_state = ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_empty_55_state . clone () as f32) == (2f64 as f32)) {
                             (if ({
                                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_is_selected }
                            ) . apply_pin (_self) . get () {
                                 (16f64) as _ }
                             else {
                                 0f64 }
                            ) as _ }
                         else {
                             if ((r#tmp_empty_55_state . clone () as f32) == (3f64 as f32)) {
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_is_selected }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
                    ) . apply_pin (_self) . get () as f32) == ((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                     + InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_current_index) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () as f32))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_state }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
                     + sp :: r#TouchArea :: FIELD_OFFSETS . r#pressed) . apply_pin (_self) . get () {
                         (1f64) as _ }
                     else {
                         if ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
                         + sp :: r#TouchArea :: FIELD_OFFSETS . r#has_hover) . apply_pin (_self) . get () {
                             (2f64) as _ }
                         else {
                             if ({
                                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_is_selected }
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     ({
                         let r#tmp_empty_55_state = ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_state }
                        ) . apply_pin (_self) . get () ;
                         ;
                         if ((r#tmp_empty_55_state . clone () as f32) == (1f64 as f32)) {
                             (if ({
                                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_is_selected }
                            ) . apply_pin (_self) . get () {
                                 (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (167772160f64 as u32) }
                                )) as _ }
                             else {
                                 slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                     (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                 else {
                                     sp :: Color :: from_argb_encoded (83886080f64 as u32) }
                                ) }
                            ) as _ }
                         else {
                             if ((r#tmp_empty_55_state . clone () as f32) == (2f64 as f32)) {
                                 (if ({
                                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_is_selected }
                                ) . apply_pin (_self) . get () {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (184549375f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (83886080f64 as u32) }
                                    )) as _ }
                                 else {
                                     slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                                         (sp :: Color :: from_argb_encoded (268435455f64 as u32)) as _ }
                                     else {
                                         sp :: Color :: from_argb_encoded (167772160f64 as u32) }
                                    ) }
                                ) as _ }
                             else {
                                 if ((r#tmp_empty_55_state . clone () as f32) == (3f64 as f32)) {
                                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 let _self = self_rc . as_pin_ref () ;
                 slint :: private_unstable_api :: set_animated_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (if ((({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_state }
                    ) . apply_pin (_self) . get () as f32) == (2f64 as f32)) {
                         (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                             (sp :: Color :: from_argb_encoded (3388997631f64 as u32)) as _ }
                         else {
                             sp :: Color :: from_argb_encoded (2566914048f64 as u32) }
                        )) as _ }
                     else {
                         slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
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
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((1.0766f64 as f64) * (sp :: WindowInner :: from_pub ((& _self . globals . get () . unwrap () . window_adapter_impl ()) . window ()) . window_item () . unwrap () . as_pin_ref () . default_font_size () . get () as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (((({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                    ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Left) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#overflow) . apply_pin (_self) . set ({
                 (sp :: r#TextOverflow :: r#Elide) as sp :: r#TextOverflow }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#text) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (({
                         let mut the_struct = slint :: StandardListViewItem :: default () ;
                         the_struct . r#text = ({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_data }
                        ) . apply_pin (_self) . get () as _ ;
                         the_struct }
                    ) . r#text) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
                 + sp :: r#ComplexText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4284534271f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4278214584f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 # [allow (unreachable_code , unused)] slint :: private_unstable_api :: set_callback_handler (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
                 + sp :: r#TouchArea :: FIELD_OFFSETS . r#clicked) . apply_pin (_self) , & self_rc , {
                     move | self_rc , args | {
                         let _self = self_rc . as_pin_ref () ;
                         ({
                             {
                                 let _ = _self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 . apply_pin (x . as_pin_ref ()) . r#fn_select (({
                                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
                                ) . apply_pin (_self) . get () as _)) ;
                                 }
                             }
                        ) ;
                         }
                     }
                ) ;
                 }
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#overflow) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke_style) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#stroke_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
             + sp :: r#ComplexText :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
             + sp :: r#TouchArea :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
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
                     InnerComponent_empty_55 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_56 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_h }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_h }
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
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_v }
                    ) . apply_pin (_self) . get ())))) ;
                     ;
                     {
                         let mut the_struct = sp :: LayoutInfo :: default () ;
                         the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                         the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                         the_struct . r#min = (40f64 as sp :: Coord) . max (((({
                             * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layoutinfo_v }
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
                     InnerComponent_empty_55 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_56 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerComponent_empty_55 :: FIELD_OFFSETS . repeater0 . apply_pin (_self) . ensure_updated (|| InnerComponent_rectangle_56 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap () . into ()) ;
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
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . get () as usize }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , {
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as sp :: Coord , 4f64 as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47_empty_54_layout_cache) . apply_pin (x . as_pin_ref ()))) . map (| x | {
                     let cache = x . get () ;
                     * cache . get ((cache [0usize] as usize) + ({
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
                    ) . apply_pin (_self) . get () as usize * 2) . unwrap_or (& (0 as sp :: Coord)) }
                ) . unwrap_or_default () as sp :: Coord ,) , 2u32 => (((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as sp :: Coord , (((({
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as f64) - ((({
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as f64)) as f64) / (2f64 as f64)) as sp :: Coord , ((((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 3u32 => (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , {
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 4u32 => (((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as f64) - (6f64 as f64)) as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_selector_62_height }
                ) . apply_pin (_self) . get () . get () as sp :: Coord , 3f64 as sp :: Coord , 0f64 as sp :: Coord , ((((((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as f64) - (({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_selector_62_height }
                ) . apply_pin (_self) . get () . get () as f64)) as f64) / (2f64 as f64)) as sp :: Coord ,) , 6u32 => (((({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height }
                ) . apply_pin (_self) . get () . get () as f64) - (4f64 as f64)) as sp :: Coord , ({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_i_layout_60_layout_cache }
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
                         * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_data }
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
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_56 {
         r#rectangle_56 : sp :: r#BasicBorderRectangle , r#rectangle_57 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_56 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_55 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_56 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (4f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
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
                     * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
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
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , {
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
                 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (({
                     let r#tmp_empty_54_padding = 4f64 ;
                     ;
                     ((((_self . parent . upgrade () . and_then (| x | x . parent . upgrade ()) . as_ref () . map (| x | ({
                         * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
                     + sp :: r#Flickable :: FIELD_OFFSETS . r#viewport_width) . apply_pin (x . as_pin_ref ())) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (r#tmp_empty_54_padding . clone () as f64)) as f64) - (r#tmp_empty_54_padding . clone () as f64)) }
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
     impl InnerComponent_rectangle_56 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_55 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_empty_55 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_56 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_56 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_56 :: FIELD_OFFSETS . r#rectangle_57 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_56) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_56 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_56 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_56 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_56 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_56 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_56 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     impl InnerComponent_empty_55 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_47 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComponent_popup_47 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_empty_55 , sp :: ItemVTable , sp :: AllowPin > ;
             6usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#empty_55 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_background_59 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#touch_area_63 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_layout_60 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_selector_62 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#i_text_61 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_empty_55) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_empty_55 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_empty_55 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_empty_55 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_empty_55 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_empty_55 {
         type Data = sp :: SharedString ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_index }
            ) . apply_pin (_self) . set (_index as _) ;
             ({
                 * & InnerComponent_empty_55 :: FIELD_OFFSETS . r#model_data }
            ) . apply_pin (_self) . set (_data) ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_empty_55 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     impl InnerComponent_popup_47 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_popup_47 , sp :: ItemVTable , sp :: AllowPin > ;
             30usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#popup_47 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#_shadow_48 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_49 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#rectangle_50 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_52 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_visibility_65 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_visibility_67 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_popup_47 :: FIELD_OFFSETS . r#flickable_viewport_53 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_opacity_30 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_opacity_34 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_32 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_36 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#vertical_bar_66 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#root_27 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#thumb_28 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#touch_area_29 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_opacity_30 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_opacity_34 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#up_scroll_button_31 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_32 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_33 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#down_scroll_button_35 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_opacity_36 }
            ) , sp :: VOffset :: new ({
                 InnerComponent_popup_47 :: FIELD_OFFSETS . r#horizontal_bar_68 }
             + {
                 * & InnerScrollBar_root_27 :: FIELD_OFFSETS . r#icon_37 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_popup_47) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_popup_47 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_popup_47 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_popup_47 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_popup_47 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] struct InnerComponent_rectangle_44 {
         r#rectangle_44 : sp :: r#BasicBorderRectangle , r#rectangle_45 : sp :: r#BasicBorderRectangle , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerComponent_rectangle_44 >> , parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 > , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerComponent_rectangle_44 {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (3f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (2f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
                 + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (3003121664f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (4294967295f64 as u32) }
                    )) as _ }
                ) ;
                 }
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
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
                     * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
                ) . apply_pin (_self) , sp :: Orientation :: Horizontal , (& _self . globals . get () . unwrap () . window_adapter_impl ())) , sp :: Orientation :: Vertical => sp :: Item :: layout_info (({
                     * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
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
                 0u32 => ((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , (_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => ((((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , (((_self . parent . upgrade () . as_ref () . map (| x | (InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width) . apply_pin (x . as_pin_ref ()))) . map (| x | x . get ()) . unwrap_or_default () . get () as f64) - (4f64 as f64)) as sp :: Coord , 2f64 as sp :: Coord , 2f64 as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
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
     impl InnerComponent_rectangle_44 {
         pub fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 >) -> core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             # ! [allow (unused)] slint :: private_unstable_api :: ensure_backend () ? ;
             let mut _self = Self :: default () ;
             _self . parent = parent . clone () as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerComboBox_root_38 > ;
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
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerComponent_rectangle_44 , sp :: ItemVTable , sp :: AllowPin > ;
             2usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_44 }
            ) , sp :: VOffset :: new ({
                 * & InnerComponent_rectangle_44 :: FIELD_OFFSETS . r#rectangle_45 }
            )] . into_boxed_slice () . try_into () . unwrap ()) }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerComponent_rectangle_44) ;
         }
     ;
     impl sp :: PinnedDrop for InnerComponent_rectangle_44 {
         fn drop (self : core :: pin :: Pin < & mut InnerComponent_rectangle_44 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: ItemTree for InnerComponent_rectangle_44 {
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (self , & sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor , visit_dynamic) ;
             # [allow (unused)] fn visit_dynamic (_self : :: core :: pin :: Pin < & InnerComponent_rectangle_44 > , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ > , dyn_index : u32) -> sp :: VisitChildrenResult {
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
     impl sp :: RepeatedItemTree for InnerComponent_rectangle_44 {
         type Data = () ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerComponent_rectangle_44 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn box_layout_data (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation) -> sp :: BoxLayoutCellData {
             sp :: BoxLayoutCellData {
                 constraint : self . as_ref () . layout_info (o) }
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] pub struct InnerApp {
         r#root_1 : sp :: r#WindowItem , r#rectangle_2 : sp :: r#Empty , r#rectangle_3 : sp :: r#BasicBorderRectangle , r#textinput_4 : sp :: r#TextInput , r#empty_7 : sp :: r#Empty , r#empty_8 : sp :: r#Empty , r#text_9 : sp :: r#SimpleText , r#button_5 : InnerButton_root_11 , r#button_6 : InnerButton_root_11 , r#combobox_10 : InnerComboBox_root_38 , r#root_1_empty_7_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_1_empty_8_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord , > > , r#root_1_empty_8_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , r#root_1_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , r#root_1_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerApp >> , globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , tree_index : :: core :: cell :: Cell < u32 > , tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerApp {
         fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             InnerButton_root_11 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_5 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 5u32 - 1 , tree_index_of_first_child + 7u32 - 1) ;
             InnerButton_root_11 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_6 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 6u32 - 1 , tree_index_of_first_child + 14u32 - 1) ;
             InnerComboBox_root_38 :: init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#combobox_10 }
             . apply_pin (x)) , _self . globals . get () . unwrap () . clone () , tree_index_of_first_child + 23u32 - 1 , tree_index_of_first_child + 24u32 - 1) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
             + sp :: r#WindowItem :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4278225032f64 as u32))) as slint :: Brush }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = ({
                                 * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layoutinfo_v }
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
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                         r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [{
                             let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                             the_struct . r#constraint = sp :: Item :: layout_info (({
                                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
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
                                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                                 + {
                                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_h }
                                ) . apply_pin (_self) . get ())))) ;
                                 ;
                                 {
                                     let mut the_struct = sp :: LayoutInfo :: default () ;
                                     the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                                     the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                     the_struct . r#min = (160f64 as sp :: Coord) . max (((({
                                         InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                                     + {
                                         * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
                                    ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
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
                         as _ , r#size : 700f64 as _ , r#spacing : 0f64 as _ , }
                     as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [{
                         let mut the_struct = sp :: BoxLayoutCellData :: default () ;
                         the_struct . r#constraint = sp :: Item :: layout_info (({
                             * & InnerApp :: FIELD_OFFSETS . r#text_9 }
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
                                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                             + {
                                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
                            ) . apply_pin (_self) . get ())))) ;
                             ;
                             {
                                 let mut the_struct = sp :: LayoutInfo :: default () ;
                                 the_struct . r#max = (r#layout_info . clone ()) . r#max as _ ;
                                 the_struct . r#max_percent = (r#layout_info . clone ()) . r#max_percent as _ ;
                                 the_struct . r#min = (32f64 as sp :: Coord) . max (((({
                                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                                 + {
                                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_layout_41_layoutinfo_v }
                                ) . apply_pin (_self) . get ()) . r#min as sp :: Coord)) as _ ;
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
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_layoutinfo_v }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (((sp :: Item :: layout_info (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1 }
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
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4294967295f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded (4280500561f64 as u32))) as slint :: Brush }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (18f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set ({
                 ((400f64 as i32)) as i32 }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set ({
                 (sp :: r#InputType :: r#Text) as sp :: r#InputType }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set ({
                 (false) as bool }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4286611584f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set ({
                 (sp :: Color :: from_argb_encoded (4278190080f64 as u32)) as sp :: Color }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Your Search")) as sp :: SharedString }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (600f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
            ) . apply_pin (_self) . set ({
                 (sp :: r#AccessibleRole :: r#None) as sp :: r#AccessibleRole }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_colorize_icon }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_icon }
            ) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_5 . into () , sp :: Slice :: from_slice (b"png"))) as sp :: Image }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (50f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (599f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
            ) . apply_pin (_self) . set ({
                 (sp :: r#AccessibleRole :: r#None) as sp :: r#AccessibleRole }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_colorize_icon }
            ) . apply_pin (_self) . set ({
                 (true) as bool }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (30f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_icon }
            ) . apply_pin (_self) . set ({
                 (sp :: load_image_from_embedded_data (SLINT_EMBEDDED_RESOURCE_6 . into () , sp :: Slice :: from_slice (b"svg"))) as sp :: Image }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (50f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_x }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (649f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_y }
            ) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (1f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#text_9 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#color) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (slint :: Brush :: SolidColor (slint :: Brush :: SolidColor (if InnerFluentPalette_70 :: FIELD_OFFSETS . r#dark_color_scheme . apply_pin (_self . globals . get () . unwrap () . global_FluentPalette_70 . as_ref ()) . get () {
                         (sp :: Color :: from_argb_encoded (4294967295f64 as u32)) as _ }
                     else {
                         sp :: Color :: from_argb_encoded (3858759680f64 as u32) }
                    ) . color ())) as _ }
                ) ;
                 }
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (15f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#text_9 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#height) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Type of the search:")) as sp :: SharedString }
            ) ;
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     * & InnerApp :: FIELD_OFFSETS . r#text_9 }
                 + sp :: r#SimpleText :: FIELD_OFFSETS . r#width) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                 + {
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_height }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                    ) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                 + {
                     InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
                 + {
                     * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24_model }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (sp :: VecModel :: < sp :: SharedString > :: from (sp :: vec ! [sp :: SharedString :: from ("Normal") as _ , sp :: SharedString :: from ("pdf") as _ , sp :: SharedString :: from ("png") as _ , sp :: SharedString :: from ("JPEG") as _]))) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                 + {
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_width }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                    ) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                ) ;
                 }
             {
                 slint :: private_unstable_api :: set_property_binding (({
                     InnerApp :: FIELD_OFFSETS . r#combobox_10 }
                 + {
                     * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38_x }
                ) . apply_pin (_self) , & self_rc , move | self_rc | {
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: LogicalLength :: new (({
                         * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                    ) . apply_pin (_self) . get () [2usize] as sp :: Coord)) as _ }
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
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_radius) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
             + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#border_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#enabled) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_family) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_italic) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#height) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#input_type) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#letter_spacing) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#read_only) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_background_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#selection_foreground_color) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#single_line) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#text_cursor_width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#width) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
             + sp :: r#TextInput :: FIELD_OFFSETS . r#wrap) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_colorize_icon }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_accessible_role }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_colorize_icon }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_height }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_width }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_x }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11_y }
            ) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_size) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#font_weight) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#horizontal_alignment) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#text) . apply_pin (_self) . set_constant () ;
             ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
             + sp :: r#SimpleText :: FIELD_OFFSETS . r#vertical_alignment) . apply_pin (_self) . set_constant () ;
             }
         fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             # ! [allow (unused)] let _self = self_rc . as_pin_ref () ;
             InnerButton_root_11 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_5 }
             . apply_pin (x)) ,) ;
             InnerButton_root_11 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#button_6 }
             . apply_pin (x)) ,) ;
             InnerComboBox_root_38 :: user_init (sp :: VRcMapped :: map (self_rc . clone () , | x | {
                 * & Self :: FIELD_OFFSETS . r#combobox_10 }
             . apply_pin (x)) ,) ;
             }
         fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_5 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 0u32 , order , visitor) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_6 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 3u32 , order , visitor) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_10 }
                     . apply_pin (_self) . visit_dynamic_children (dyn_index - 6u32 , order , visitor) }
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
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_5 }
                     . apply_pin (_self) . subtree_range (dyn_index - 0u32) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_6 }
                     . apply_pin (_self) . subtree_range (dyn_index - 3u32) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_10 }
                     . apply_pin (_self) . subtree_range (dyn_index - 6u32) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn subtree_component (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             # ! [allow (unused)] let _self = self ;
             match dyn_index {
                 0u32 ..= 2u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_5 }
                     . apply_pin (_self) . subtree_component (dyn_index - 0u32 , subtree_index , result) }
                 3u32 ..= 5u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#button_6 }
                     . apply_pin (_self) . subtree_component (dyn_index - 3u32 , subtree_index , result) }
                 6u32 ..= 6u32 => {
                     {
                         * & Self :: FIELD_OFFSETS . r#combobox_10 }
                     . apply_pin (_self) . subtree_component (dyn_index - 6u32 , subtree_index , result) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn index_property (self : :: core :: pin :: Pin < & Self >) -> usize {
             # ! [allow (unused)] let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             # ! [allow (unused)] let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (800f64 as sp :: Coord , 800f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 1u32 => (30f64 as sp :: Coord , 700f64 as sp :: Coord , 50f64 as sp :: Coord , 385f64 as sp :: Coord ,) , 2u32 => (30f64 as sp :: Coord , 600f64 as sp :: Coord , 50f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 3u32 => (30f64 as sp :: Coord , 700f64 as sp :: Coord , 0f64 as sp :: Coord , 50f64 as sp :: Coord ,) , 4u32 => (30f64 as sp :: Coord , 600f64 as sp :: Coord , 0f64 as sp :: Coord , 0f64 as sp :: Coord ,) , 5u32 => (30f64 as sp :: Coord , 50f64 as sp :: Coord , 599f64 as sp :: Coord , 1f64 as sp :: Coord ,) , 6u32 => (30f64 as sp :: Coord , 50f64 as sp :: Coord , 649f64 as sp :: Coord , 1f64 as sp :: Coord ,) , 21u32 => (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , 700f64 as sp :: Coord , 0f64 as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord ,) , 22u32 => (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                ) . apply_pin (_self) . get () [0usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 23u32 => (({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_7_layout_cache }
                ) . apply_pin (_self) . get () [1usize] as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                ) . apply_pin (_self) . get () [3usize] as sp :: Coord , ({
                     * & InnerApp :: FIELD_OFFSETS . r#root_1_empty_8_layout_cache }
                ) . apply_pin (_self) . get () [2usize] as sp :: Coord , 0f64 as sp :: Coord ,) , 7u32 ..= 13u32 => return {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . item_geometry (index - 7u32 + 1) , 14u32 ..= 20u32 => return {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . item_geometry (index - 14u32 + 1) , 24u32 ..= 30u32 => return {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . item_geometry (index - 24u32 + 1) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             # ! [allow (unused)] let _self = self ;
             match index {
                 22u32 => sp :: r#AccessibleRole :: r#Text , 23u32 => sp :: r#AccessibleRole :: r#Combobox , 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessible_role (0) , 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessible_role (index - 7u32 + 1) , 6u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessible_role (0) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessible_role (index - 14u32 + 1) , 23u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessible_role (0) , 24u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessible_role (index - 24u32 + 1) , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty ,) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match (index , what) {
                 (22u32 , sp :: AccessibleStringProperty :: r#Label) => sp :: Some (sp :: SharedString :: from ("Type of the search:")) , (5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (7u32 ..= 13u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessible_string_property (index - 7u32 + 1 , what) , (6u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (14u32 ..= 20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessible_string_property (index - 14u32 + 1 , what) , (23u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessible_string_property (0 , what) , (24u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessible_string_property (index - 24u32 + 1 , what) , _ => sp :: None , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             # ! [allow (unused)] let _self = self ;
             match (index , action) {
                 (5u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (7u32 ..= 13u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . accessibility_action (index - 7u32 + 1 , action) , (6u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (14u32 ..= 20u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . accessibility_action (index - 14u32 + 1 , action) , (23u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessibility_action (0 , action) , (24u32 ..= 30u32 , _) => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . accessibility_action (index - 24u32 + 1 , action) , _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             # ! [allow (unused)] let _self = self ;
             match index {
                 5u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 7u32 + 1) , 6u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 14u32 + 1) , 23u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . supported_accessibility_actions (0) , 24u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . supported_accessibility_actions (index - 24u32 + 1) , _ => :: core :: default :: Default :: default () , }
             }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: Option < sp :: SharedString > {
             # ! [allow (unused)] let _self = self ;
             match index {
                 7u32 ..= 13u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_5 }
                 . apply_pin (_self) . item_element_infos (index - 7u32 + 1) , 14u32 ..= 20u32 => {
                     * & Self :: FIELD_OFFSETS . r#button_6 }
                 . apply_pin (_self) . item_element_infos (index - 14u32 + 1) , 24u32 ..= 30u32 => {
                     * & Self :: FIELD_OFFSETS . r#combobox_10 }
                 . apply_pin (_self) . item_element_infos (index - 24u32 + 1) , _ => {
                     :: core :: default :: Default :: default () }
                 }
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
             31usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 2u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 4u32 , parent_index : 1u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 21u32 , parent_index : 1u32 , item_array_index : 3u32 , }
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
                 is_accessible : false , children_count : 2u32 , children_index : 22u32 , parent_index : 3u32 , item_array_index : 15u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 24u32 , parent_index : 21u32 , item_array_index : 16u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 3u32 , children_index : 24u32 , parent_index : 21u32 , item_array_index : 17u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 27u32 , parent_index : 23u32 , item_array_index : 18u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 29u32 , parent_index : 23u32 , item_array_index : 19u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 6u32 , parent_index : 23u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 28u32 , parent_index : 24u32 , item_array_index : 20u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 29u32 , parent_index : 27u32 , item_array_index : 21u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 31u32 , parent_index : 25u32 , item_array_index : 22u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 0u32 , children_index : 31u32 , parent_index : 25u32 , item_array_index : 23u32 , }
            ] ;
             & ITEM_TREE }
         fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             static ITEM_ARRAY : sp :: OnceBox < [sp :: VOffset < InnerApp , sp :: ItemVTable , sp :: AllowPin > ;
             24usize] > = sp :: OnceBox :: new () ;
             & * ITEM_ARRAY . get_or_init (|| sp :: vec ! [sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#root_1 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_2 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#rectangle_3 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#empty_7 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#textinput_4 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#root_11 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_5 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_background_12 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_touch_area_19 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_focus_scope_20 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#button_6 }
             + {
                 * & InnerButton_root_11 :: FIELD_OFFSETS . r#i_border_13 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#empty_8 }
            ) , sp :: VOffset :: new ({
                 * & InnerApp :: FIELD_OFFSETS . r#text_9 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#root_38 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
             + {
                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#root_24 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#background_40 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
             + {
                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_focus_scope_25 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 InnerComboBox_root_38 :: FIELD_OFFSETS . r#base_39 }
             + {
                 * & InnerComboBoxBase_root_24 :: FIELD_OFFSETS . r#i_touch_area_26 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#text_42 }
            ) , sp :: VOffset :: new ({
                 InnerApp :: FIELD_OFFSETS . r#combobox_10 }
             + {
                 * & InnerComboBox_root_38 :: FIELD_OFFSETS . r#icon_43 }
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
         global_ColorSchemeSelector_69 : :: core :: pin :: Pin < sp :: Rc < InnerColorSchemeSelector_69 >> , global_FluentPalette_70 : :: core :: pin :: Pin < sp :: Rc < InnerFluentPalette_70 >> , window_adapter : sp :: OnceCell < sp :: WindowAdapterRc > , root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable > , }
     impl SharedGlobals {
         fn new (root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable >) -> Self {
             Self {
                 global_ColorSchemeSelector_69 : InnerColorSchemeSelector_69 :: new () , global_FluentPalette_70 : InnerFluentPalette_70 :: new () , window_adapter : :: core :: default :: Default :: default () , root_item_tree_weak , }
             }
         fn init (self : & sp :: Rc < Self >) {
             self . global_ColorSchemeSelector_69 . clone () . init (self) ;
             self . global_FluentPalette_70 . clone () . init (self) ;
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
     static SLINT_EMBEDDED_RESOURCE_3 : & 'static [u8] = b"<svg width=\"8\" height=\"6\" viewBox=\"0 0 8 6\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0.992188 6C0.854167 6 0.72526 5.97396 0.605469 5.92188C0.485677 5.86719 0.380208 5.79557 0.289062 5.70703C0.200521 5.61589 0.130208 5.51042 0.078125 5.39062C0.0260417 5.26823 0 5.13802 0 5C0 4.89062 0.0143229 4.79036 0.0429688 4.69922C0.0742188 4.60807 0.119792 4.51823 0.179688 4.42969L2.78125 0.644531C2.84896 0.545573 2.92839 0.458333 3.01953 0.382812C3.11068 0.307292 3.20833 0.244792 3.3125 0.195312C3.41927 0.143229 3.53125 0.104167 3.64844 0.078125C3.76562 0.0520833 3.88281 0.0390625 4 0.0390625C4.11719 0.0390625 4.23438 0.0520833 4.35156 0.078125C4.46875 0.104167 4.57943 0.143229 4.68359 0.195312C4.79036 0.244792 4.88932 0.307292 4.98047 0.382812C5.07161 0.458333 5.15104 0.545573 5.21875 0.644531L7.82031 4.42969C7.88021 4.51823 7.92448 4.60807 7.95312 4.69922C7.98438 4.79036 8 4.89062 8 5C8 5.13802 7.97396 5.26823 7.92188 5.39062C7.86979 5.51042 7.79948 5.61589 7.71094 5.70703C7.6224 5.79557 7.51693 5.86719 7.39453 5.92188C7.27474 5.97396 7.14714 6 7.01172 6H0.992188Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_4 : & 'static [u8] = b"<svg width=\"12\" height=\"12\" viewBox=\"0 0 12 12\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M11.8527 0.645818C12.0484 0.840732 12.0489 1.15731 11.854 1.35292L6.38902 6.83741C6.17408 7.05312 5.82477 7.05312 5.60982 6.83741L0.14484 1.35292C-0.0500734 1.15731 -0.0495088 0.840731 0.1461 0.645817C0.34171 0.450903 0.658292 0.451467 0.853206 0.647077L5.99942 5.81166L11.1456 0.647077C11.3406 0.451468 11.6571 0.450904 11.8527 0.645818Z\" fill=\"white\" fill-opacity=\"0.786\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_2 : & 'static [u8] = b"<svg width=\"6\" height=\"8\" viewBox=\"0 0 6 8\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 4C0 3.75521 0.0572917 3.52604 0.171875 3.3125C0.286458 3.09635 0.44401 2.91927 0.644531 2.78125L4.42969 0.179687C4.51823 0.119792 4.60807 0.0755208 4.69922 0.046875C4.79036 0.015625 4.89062 0 5 0C5.13542 0 5.26432 0.0260417 5.38672 0.078125C5.50911 0.130208 5.61458 0.201823 5.70312 0.292969C5.79427 0.38151 5.86589 0.485677 5.91797 0.605469C5.97266 0.72526 6 0.854167 6 0.992187L6 7.00781C6 7.14583 5.97266 7.27474 5.91797 7.39453C5.86589 7.51432 5.79427 7.61979 5.70313 7.71094C5.61458 7.79948 5.50911 7.86979 5.38672 7.92187C5.26432 7.97396 5.13542 8 5 8C4.79427 8 4.60417 7.9401 4.42969 7.82031L0.644531 5.21875C0.44401 5.08073 0.286458 4.90495 0.171875 4.69141C0.0572917 4.47526 0 4.24479 0 4Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_0 : & 'static [u8] = b"<svg width=\"6\" height=\"8\" viewBox=\"0 0 6 8\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 7.00781L0 0.992187C0 0.854167 0.0260417 0.72526 0.078125 0.605469C0.132812 0.485677 0.204427 0.38151 0.292969 0.292969C0.384115 0.201823 0.489583 0.130208 0.609375 0.078125C0.731771 0.0260417 0.861979 0 1 0C1.20573 0 1.39583 0.0598958 1.57031 0.179687L5.35547 2.78125C5.55859 2.92187 5.71615 3.09896 5.82813 3.3125C5.94271 3.52604 6 3.75521 6 4C6 4.24479 5.94271 4.47396 5.82813 4.6875C5.71615 4.90104 5.55859 5.07812 5.35547 5.21875L1.57031 7.82031C1.39583 7.9401 1.20573 8 1 8C0.861979 8 0.731771 7.97396 0.609375 7.92188C0.489583 7.86979 0.384115 7.79948 0.292969 7.71094C0.204427 7.61979 0.132813 7.51432 0.078125 7.39453C0.0260417 7.27474 0 7.14583 0 7.00781Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     static SLINT_EMBEDDED_RESOURCE_6 : & 'static [u8] = :: core :: include_bytes ! ("E:\\Документи\\GitHub\\GoogleSearchHelper\\icons\\copy-link.svg") ;
     static SLINT_EMBEDDED_RESOURCE_5 : & 'static [u8] = :: core :: include_bytes ! ("E:\\Документи\\GitHub\\GoogleSearchHelper\\icons\\copy.png") ;
     static SLINT_EMBEDDED_RESOURCE_1 : & 'static [u8] = b"<svg width=\"8\" height=\"6\" viewBox=\"0 0 8 6\" fill=\"none\" xmlns=\"http://www.w3.org/2000/svg\">\n<path d=\"M0 1C0 0.864583 0.0260417 0.735677 0.078125 0.613281C0.130208 0.490885 0.200521 0.385417 0.289062 0.296875C0.380208 0.205729 0.485677 0.134115 0.605469 0.0820312C0.72526 0.0273438 0.854167 0 0.992188 0H7.01172C7.14714 0 7.27474 0.0260417 7.39453 0.078125C7.51693 0.130208 7.6224 0.201823 7.71094 0.292969C7.79948 0.384115 7.86979 0.490885 7.92188 0.613281C7.97396 0.733073 8 0.860677 8 0.996094C8 1.10547 7.98438 1.20573 7.95312 1.29688C7.92448 1.38802 7.88021 1.47917 7.82031 1.57031L5.21875 5.35547C5.08073 5.55599 4.90365 5.71354 4.6875 5.82812C4.47396 5.94271 4.24479 6 4 6C3.75521 6 3.52474 5.94271 3.30859 5.82812C3.09505 5.71354 2.91927 5.55599 2.78125 5.35547L0.179688 1.57031C0.119792 1.48177 0.0742188 1.39193 0.0429688 1.30078C0.0143229 1.20964 0 1.10938 0 1Z\" fill=\"white\" fill-opacity=\"0.5442\" />\n</svg>\n" ;
     const _THE_SAME_VERSION_MUST_BE_USED_FOR_THE_COMPILER_AND_THE_RUNTIME : slint :: VersionCheck_1_8_0 = slint :: VersionCheck_1_8_0 ;
     }
 # [allow (unused_imports)] pub use slint_generatedApp :: {
     r#App , r#TextStyle , }
 ;
 # [allow (unused_imports)] pub use slint :: {
     ComponentHandle as _ , Global as _ , ModelExt as _ }
 ;
