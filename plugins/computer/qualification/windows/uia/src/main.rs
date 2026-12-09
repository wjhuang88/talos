use std::{error::Error, process::ExitCode};
use uiautomation::{UIAutomation, patterns::UIValuePattern};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [pid, nonce, window, control] = args.as_slice() else {
        return Err("expected fixture PID, nonce, window and textbox handles".into());
    };
    let pid = pid.parse::<u32>()?;
    let api = UIAutomation::new()?;
    let window = api.element_from_handle(window.parse::<isize>()?.into())?;
    let control = api.element_from_handle(control.parse::<isize>()?.into())?;
    let walker = api.get_control_view_walker()?;
    if window.get_process_id()? != pid
        || control.get_process_id()? != pid
        || window.get_name()? != format!("Talos-I360-{nonce}-target")
    {
        return Err("fixture identity or target precondition failed".into());
    }
    if !api.compare_elements(&walker.get_parent(&control)?, &window)? {
        return Ok(ExitCode::from(77));
    }
    let value = control.get_pattern::<UIValuePattern>()?;
    if value.is_readonly()? || value.get_value()? != "initial" {
        return Err("fixture value precondition failed".into());
    }
    if !api.compare_elements(&walker.get_parent(&control)?, &window)? {
        return Ok(ExitCode::from(77));
    }
    value.set_value("目标✓")?;
    Ok(ExitCode::SUCCESS)
}
