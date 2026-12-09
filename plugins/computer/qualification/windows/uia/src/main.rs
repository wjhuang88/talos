use std::error::Error;
use uiautomation::{UIAutomation, patterns::UIValuePattern};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [pid, nonce, window, control] = args.as_slice() else {
        return Err("expected fixture PID, nonce, window and textbox handles".into());
    };
    let pid = pid.parse::<u32>()?;
    let api = UIAutomation::new()?;
    let window = api.element_from_handle(window.parse::<isize>()?.into())?;
    let control = api.element_from_handle(control.parse::<isize>()?.into())?;
    let walker = api.get_control_view_walker()?;
    let value = control.get_pattern::<UIValuePattern>()?;
    if window.get_process_id()? != pid
        || control.get_process_id()? != pid
        || window.get_name()? != format!("Talos-I360-{nonce}-target")
        || value.is_readonly()?
        || value.get_value()? != "initial-target"
        || !api.compare_elements(&walker.get_parent(&control)?, &window)?
    {
        return Err("fixture identity or target precondition failed".into());
    }
    value.set_value("目标✓")?;
    Ok(())
}
