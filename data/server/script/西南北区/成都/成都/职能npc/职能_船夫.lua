--西南北区 成都 船夫对话

CurWharf = 9;
Include("\\script\\global\\station.lua")
-- T2-hub: cắt Include missions/autohang (hệ treo máy chưa cài)
---------------------------------------------------------------
function main(sel)
	Talk(1, "", "Không biết bao giờ ở đây mới có một bến tàu!")
end;

function  OnCancel()
   Talk(1,"","Không tiền không thể ngồi thuyền! ")
end;

---------------------------------------------------------------
-- T2-hub: cắt hàm đi Đào Hoa đảo qua autohang chưa cài
---------------------------------------------------------------
