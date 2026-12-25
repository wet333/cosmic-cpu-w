//! La hoja del plano: un marco dividido en campos con líneas finas. No hay tarjetas ni huecos.

use super::paint::{self, Paint};
use super::words::{muted, one_line};
use crate::app::Message;
use cosmic::iced::mouse::Cursor;
use cosmic::iced::{Alignment, Background, Border, Color, Length, Padding, Rectangle};
use cosmic::widget::canvas::{self, Geometry};
use cosmic::widget::{self, Column, column, container, icon, row, text};
use cosmic::{Element, Renderer, Theme, theme};

/// Cuánta tinta llevan el marco, la línea de abajo del rótulo y las que separan los campos.
const BORDER: f32 = 0.55;
const STRONG: f32 = 0.85;
const DIVIDER: f32 = 0.26;

/// El rótulo: qué hoja es, y a la derecha un dato de la medición. Si la hoja tiene pestañas van abajo, de
/// lado a lado, porque cambian todas las columnas.
pub struct TitleBlock<'a> {
    pub icon: Option<&'static str>,
    pub title: String,
    pub detail: String,
    pub cell: Option<Element<'a, Message>>,
    pub tabs: Option<Element<'a, Message>>,
}

/// La hoja entera: el rótulo y, abajo, los campos de cada columna.
pub fn sheet<'a>(
    title: TitleBlock<'a>,
    columns: Vec<Vec<Element<'a, Message>>>,
) -> Element<'a, Message> {
    // Cada columna cierra con una línea: si no, en las más cortas quedarían sueltas las de adentro. La de
    // la más larga caería pegada al marco, así que ese píxel se deja afuera, y un pelo más por los decimales.
    let columns = columns.into_iter();
    let columns = columns.map(|fields| stacked(fields).push(across(DIVIDER)).into());
    let columns = container(side_by_side(columns))
        .padding(Padding::ZERO.bottom(-1.01))
        .clip(true);
    let content = column![title.view(), columns];
    let style = |theme: &Theme| container::Style {
        border: Border {
            color: Paint::of(theme).trace(BORDER),
            width: 1.0,
            radius: 0.0.into(),
        },
        snap: true,
        ..Default::default()
    };
    container(content)
        .class(theme::Container::custom(style))
        .padding(1)
        .width(Length::Fill)
        .into()
}

impl<'a> TitleBlock<'a> {
    fn view(self) -> Element<'a, Message> {
        let spacing = theme::spacing();
        let words = column![text::title3(self.title), muted(text::body(self.detail))]
            .spacing(spacing.space_xxxs)
            .width(Length::Fill);
        let title = row![]
            .push_maybe(self.icon.map(|name| icon::from_name(name).size(24)))
            .push(words)
            .spacing(spacing.space_s)
            .align_y(Alignment::Center);
        let tabs = self.tabs.map(|tabs| column![tabs, across(DIVIDER)]);
        column![divided(field(title), self.cell), across(STRONG)]
            .push_maybe(tabs)
            .into()
    }
}

/// Un casillero del rótulo: su nombre chico arriba y su valor abajo.
pub fn cell<'a>(name: String, value: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let content = column![muted(text::caption(name)), value.into()].spacing(spacing.space_xxxs);
    container(content)
        .padding([spacing.space_xs, spacing.space_s])
        .into()
}

/// El margen que lleva todo adentro de la hoja.
pub fn field<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let spacing = theme::spacing();
    container(content)
        .padding([spacing.space_xs, spacing.space_s])
        .width(Length::Fill)
        .into()
}

/// El nombre de un campo y, a la derecha, una aclaración corta.
pub fn band<'a>(title: String, detail: Option<String>) -> Element<'a, Message> {
    field(heading(title, detail))
}

/// Lo que lleva adentro una [`band`]. Si falta lugar, la que se parte es la aclaración.
pub fn heading<'a>(title: String, detail: Option<String>) -> Element<'a, Message> {
    let detail = detail.map(|detail| {
        let detail = muted(text::caption(detail));
        detail.width(Length::Fill).align_x(Alignment::End)
    });
    row![one_line(text::heading(title))]
        .push_maybe(detail)
        .spacing(theme::spacing().space_s)
        .align_y(Alignment::Center)
        .into()
}

/// Un campo con su nombre.
pub fn titled<'a>(
    title: String,
    detail: Option<String>,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let spacing = theme::spacing();
    let content = container(content)
        .padding([0, spacing.space_s, spacing.space_s, spacing.space_s])
        .width(Length::Fill);
    column![band(title, detail), content].into()
}

/// Uno abajo del otro, con una línea entre cada dos.
pub fn stacked<'a>(
    fields: impl IntoIterator<Item = Element<'a, Message>>,
) -> Column<'a, Message, Theme> {
    let mut fields = fields.into_iter();
    let first = Column::new().push_maybe(fields.next());
    fields.fold(first, |column, field| {
        column.push(across(DIVIDER)).push(field)
    })
}

/// Uno al lado del otro, todos del mismo ancho, con una línea entre cada dos.
pub fn side_by_side<'a>(
    fields: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let fields = fields.into_iter();
    let mut fields = fields.map(|field| container(field).width(Length::Fill).into());
    let first = fields.next().unwrap_or_else(nothing);
    divided(first, fields)
}

/// Uno al lado del otro, cada uno de su ancho, con una línea entre cada dos.
fn divided<'a>(
    first: Element<'a, Message>,
    others: impl IntoIterator<Item = Element<'a, Message>>,
) -> Element<'a, Message> {
    let others = others.into_iter();
    others
        .fold(row![first], |row, field| row.push(down()).push(field))
        // Las líneas piden todo el alto que haya, y la fila pediría lo mismo por ellas.
        .height(Length::Shrink)
        .into()
}

/// Filas de `columns`, con líneas entre todas. A la última le pueden sobrar lugares.
pub fn grid<'a>(items: Vec<Element<'a, Message>>, columns: usize) -> Element<'a, Message> {
    let mut lines = Vec::new();
    let mut items = items.into_iter();
    while items.len() > 0 {
        let mut line: Vec<_> = items.by_ref().take(columns).collect();
        line.resize_with(columns, nothing);
        lines.push(side_by_side(line));
    }
    stacked(lines).into()
}

/// Un lugar vacío de una fila.
pub(super) fn nothing<'a>() -> Element<'a, Message> {
    widget::space::horizontal().into()
}

/// Un dibujo sobre papel cuadriculado, con sus datos al lado. `width` es lo que ocupa el dibujo con su
/// margen. Si no hay lugar (`None`), los datos van abajo.
pub fn beside<'a>(
    width: Option<f32>,
    drawing: impl Into<Element<'a, Message>>,
    data: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let on_paper = |content: Element<'a, Message>, width: Length| {
        let paper = widget::canvas(GraphPaper).width(width).height(Length::Fill);
        cosmic::iced::widget::stack![content].push_under(paper)
    };
    match width {
        Some(width) => {
            let drawing = container(drawing).width(width);
            let data = container(data).width(Length::Fill);
            on_paper(divided(drawing.into(), [data.into()]), width.into()).into()
        }
        None => {
            let drawing = container(drawing).width(Length::Fill);
            let drawing = on_paper(drawing.into(), Length::Fill);
            column![drawing, across(DIVIDER), data.into()].into()
        }
    }
}

/// Una línea de lado a lado.
fn across<'a>(ink: f32) -> Element<'a, Message> {
    container(widget::space::horizontal())
        .class(background(move |paint| paint.trace(ink)))
        .width(Length::Fill)
        .height(1)
        .into()
}

/// Una línea de arriba a abajo, tan alta como lo que tenga al lado.
fn down<'a>() -> Element<'a, Message> {
    container(widget::space::vertical())
        .class(background(|paint| paint.trace(DIVIDER)))
        .width(1)
        .height(Length::Fill)
        .into()
}

/// Un fondo de un color. `snap` lo lleva a píxeles enteros: si no, una línea a una altura con decimales se
/// reparte entre dos y se ve borrosa.
pub fn background<'a>(color: impl Fn(Paint) -> Color + 'a) -> theme::Container<'a> {
    theme::Container::custom(move |theme| container::Style {
        background: Some(Background::Color(color(Paint::of(theme)))),
        snap: true,
        ..Default::default()
    })
}

/// El papel cuadriculado: una línea cada 20 píxeles, y una más marcada cada 100.
struct GraphPaper;

impl<Message> canvas::Program<Message, Theme, Renderer> for GraphPaper {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        const STEP: f32 = 20.0;
        let paint = Paint::of(theme);
        let mut frame = paint::frame(renderer, bounds);
        let (width, height) = (bounds.width, bounds.height);
        let stroke = |i: usize| {
            let ink = if i.is_multiple_of(5) { 0.11 } else { 0.055 };
            paint::solid(paint.trace(ink), 1.0)
        };
        let at = |i: usize| paint::crisp(i as f32 * STEP);
        for i in 1..=(width / STEP) as usize {
            frame.stroke(&paint::line((at(i), 0.0), (at(i), height)), stroke(i));
        }
        for i in 1..=(height / STEP) as usize {
            frame.stroke(&paint::line((0.0, at(i)), (width, at(i))), stroke(i));
        }
        vec![frame.into_geometry()]
    }
}
