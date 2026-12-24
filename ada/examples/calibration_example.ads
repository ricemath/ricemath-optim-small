--  The calibration example of docs/ada.md. A test keeps this file equal to
--  the page.
package Calibration_Example is
   procedure Run (Put : not null access procedure (Line : String));
   --  Send each output line to Put.
end Calibration_Example;
