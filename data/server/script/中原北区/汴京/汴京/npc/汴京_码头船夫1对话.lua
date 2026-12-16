--中原北区 汴京府 码头船夫1对话
--suyu
--200306015

CurWharf = 3;
Include("\\script\\global\\station.lua")
---------------------------------------------------------------
function main(sel)
	Say("Sông Hoàng Hà uốn lượn chín khúc, chúng tôi đã quen sống ở đây, biết được những chỗ nguy hiểm. Không biết khách nhân muốn đi đến đoạn nào? Có đi không? ", 2, "Ngồi thuyền/WharfFun", "Không ngồi/OnCancel");

end;

---------------------------------------------------------------
function  OnCancel()

   Say("Không tiền không thể lên thuyền! ",0)

end;

---------------------------------------------------------------
---------------------------------------------------------------
