--西北南区 凤翔府 码头船夫对话
--suyu
--200306015

CurWharf = 1;
Include("\\script\\global\\station.lua")

---------------------------------------------------------------
function main(sel)
	Say("Hoàng hà chín khúc uốn quanh, em bờ bên ấy còn anh bên này....", 2, "Ngồi thuyền/WharfFun", "Không ngồi/OnCancel");

end;

---------------------------------------------------------------
function  OnCancel()

   Say("Không tiền không thể lên thuyền! ",0)

end;


---------------------------------------------------------------
---------------------------------------------------------------
