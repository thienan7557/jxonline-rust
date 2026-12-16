--中原北区 汴京府 码头船夫3对话
--suyu
--200306015

CurWharf = 3;
Include("\\script\\global\\station.lua")
---------------------------------------------------------------
function main(sel)

	Say("Thuyền phu chúng tôi chỉ biết dựa vào sông Hoàng Hà để sống. Sống trên sông Hoàng Hà, chết bên sông Hoàng Hà, nó giống như tính mạng của chúng tôi vậy. Ngươi có lên không? ", 2, "Ngồi thuyền/WharfFun", "Không ngồi/OnCancel");

end;

---------------------------------------------------------------
function  OnCancel()

   Say("Không tiền không thể lên thuyền! ",0)

end;

---------------------------------------------------------------