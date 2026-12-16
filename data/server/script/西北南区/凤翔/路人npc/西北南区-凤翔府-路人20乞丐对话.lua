--西北南区 凤翔府 路人20乞丐对话 世界任务

function main(sel)

--UTask_world36 = GetTask(64);

--if (UTask_world36 == 0) then 
--Talk(3, "select", "乞丐：唉……", "小哥，怎么在这唉声叹气的？", "乞丐：看你是外地来的吧，没见到官府前的告示吗？这几天朝廷派枢密使大人来视察，所有乞丐都不能上街乞讨，说是有碍市容，你说这枢密使大人视察跟俺们这些要饭的有什么关系，这几天做不成生意，俺一家大小可怎么过啊。")
--return
--end;

--if (UTask_world36 == 1) then 
Say("Nhìn anh chắc là người nơi khác, anh không thấy cáo thị trước cửa nha môn sao? Mấy ngày này triều đình cử quan mật sứ đến thị sát nơi đây. Vì vậy ăn xin không được ra đường. Quan mật sứ đến với việc chúng ta xin cơm thì có liên quan gì chứ? Mấy ngày nay không làm được gì, cả nhà lấy gì mà sống.", 0)
--end;

end;


function select()
Say("Nhìn anh ta thật đáng thương… ", 2, "Cho tiền /accept", "Không cho tiền /refuse");
end;


function accept()

if (GetCash() > 1000) then							--参考值
	Talk(2, "select1", "Tiểu ca! đây có ít ngân lượng, huynh cầm đỡ mà dùng!", "Chúng ta bèo nước tương phùng, ngươi lại cho ta nhiều ngân lượng như vậy, thật là một người trượng nghĩa! Thế thì...ta lăn lộn trên giang hồ cũng có không ít kinh nghiệm, ta sẽ truyền lại để ngươi phòng thân")	
else
	Say("Xem ra ngươi cũng không giàu có gì, ta chỉ nhận hảo ý của ngươi thôi.", 0)
end;

end;


function refuse()
end;


function select1()
Pay(GetCash()/3)
AddOwnExp(1000)	
SetTask(64, 1)
end;