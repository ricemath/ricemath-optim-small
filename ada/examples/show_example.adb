with Ada.Text_IO;
with Optim_Example;

--  Run the example of docs/ada.md and print its output.
procedure Show_Example is
   procedure Put (Line : String);
   procedure Put (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put;
begin
   Optim_Example.Run (Put'Access);
end Show_Example;
