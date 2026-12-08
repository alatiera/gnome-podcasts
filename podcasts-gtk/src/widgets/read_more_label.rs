use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};

use std::cell::Cell;

#[derive(Debug, Default, CompositeTemplate)]
#[template(resource = "/org/gnome/Podcasts/gtk/read_more_label.ui")]
pub struct ReadMoreLabelPriv {
    #[template_child]
    pub short_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub short_desc: TemplateChild<gtk::Box>,
    #[template_child]
    pub long_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub expand_description_button: TemplateChild<gtk::Button>,

    pub expanded: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for ReadMoreLabelPriv {
    const NAME: &'static str = "PdReadMoreLabel";
    type Type = ReadMoreLabel;
    type ParentType = gtk::Widget;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
    }

    // You must call `Widget`'s `init_template()` within `instance_init()`.
    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for ReadMoreLabelPriv {
    fn constructed(&self) {
        self.parent_constructed();

        let obj = self.obj();

        self.expand_description_button.connect_clicked(glib::clone!(
            #[weak]
            obj,
            move |_| {
                obj.set_expanded(true);
            }
        ));

        self.short_desc.set_child_visible(true);
        self.long_label.set_child_visible(false);
    }

    fn dispose(&self) {
        self.short_desc.unparent();
        self.long_label.unparent();
    }
}

impl WidgetImpl for ReadMoreLabelPriv {
    fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
        if self.expanded.get() {
            let (min_h, nat_h, min_b, nat_b) = self.long_label.measure(orientation, for_size);
            if orientation == gtk::Orientation::Vertical {
                (nat_h, nat_h, min_b, nat_b)
            } else {
                (min_h, nat_h, min_b, nat_b)
            }
        } else {
            self.short_desc.measure(orientation, for_size)
        }
    }

    fn request_mode(&self) -> gtk::SizeRequestMode {
        gtk::SizeRequestMode::WidthForHeight
    }

    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        let long_nat_h = self.long_label.measure(gtk::Orientation::Vertical, width).1;

        // If we have enough space to allocate the long label, we directly
        // allocate it.
        if long_nat_h < height {
            self.obj().set_expanded_inner(true);
        }

        if self.expanded.get() {
            self.long_label.allocate(width, height, baseline, None);
        } else {
            self.short_desc.allocate(width, height, baseline, None);
        }
    }
}

glib::wrapper! {
    pub struct ReadMoreLabel(ObjectSubclass<ReadMoreLabelPriv>)
        @extends gtk::Widget,
        @implements gtk::ConstraintTarget, gtk::Buildable, gtk::Accessible;
}

impl Default for ReadMoreLabel {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl ReadMoreLabel {
    pub(crate) fn init(&self) {
        self.set_focusable(true);
        self.set_accessible_role(gtk::AccessibleRole::Label);
    }

    fn set_expanded_inner(&self, expanded: bool) {
        let imp = self.imp();
        if expanded == imp.expanded.replace(expanded) {
            return;
        }

        // This should be only set once.
        if !expanded {
            return;
        }

        imp.long_label.set_child_visible(expanded);
        imp.short_desc.set_child_visible(!expanded);
    }

    fn set_expanded(&self, expanded: bool) {
        self.set_expanded_inner(expanded);

        self.queue_resize();
    }

    pub fn set_label(&self, label: &str) {
        let imp = self.imp();
        let markup = glib::markup_escape_text(label);

        let lines: Vec<&str> = markup.lines().collect();
        if !lines.is_empty() {
            imp.short_label.set_markup(lines[0]);
        }

        imp.long_label.set_markup(&markup);
        self.update_property(&[gtk::accessible::Property::Label(label)]);
    }
}
