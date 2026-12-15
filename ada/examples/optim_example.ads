--  The example of docs/ada.md. A test keeps this file equal to the page.
package Optim_Example is
   procedure Run (Put : not null access procedure (Line : String));
   --  Send each output line to Put.
end Optim_Example;
