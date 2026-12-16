-- 西北北区\昆仑派\npc\路人_丘英.lua
-- by xiaoyang (2004\4\20)
-- T2-sects: cắt Include/hook sự kiện xuân 2008 findnpctask (allbrother_0801_*, cần GetLocalDate chưa cài)
function main()
Uworld121 = GetTask(121)
	if (Uworld121 == 40 ) and (HaveItem(376) == 1 ) then
		Talk(7,"Uworld121_qiuying","Xin hỏi có phải là Khâu Anh?","Ai dám gọi thẳng đại danh của lão?","Tại hạ phụng lệnh của Hà cô nương đến đây","Mộ Tuyết? Người bạn kia qua đây ngồi, uống ít trà dùng ít điểm tâm. ","Không cần đâu! ở đây có 1 vật giao cho ngươi","Đây chính là khăn lụa Mộ Tuyết luôn mang bên mình! Người bạn bè,đa tạ!","Hà cô nương nói rằng ngươi nhìn thấy khăn lụa này tự nhiên sẽ hiểu rõ!")
	elseif (Uworld121 == 40 ) and (HaveItem(376) == 0 ) then
		Talk(1,"","Ngươi không đang đùa với ta chứ? Vật gìđâu?")
	elseif (Uworld121 >= 50) then
		Talk(1,"","Mộ Tuyết có nói qua với ngươi những gì không? Đại loại như bao giờ thì ta có thể gặp nàng… ")
	else
		Talk(1,"","Không có việc gì thì đứng có đến quấy rầy ta!")
	end
end

function Uworld121_qiuying()
	Talk(3,"","Hmm...! Cái lão già Dương Hồ mà xứng đáng được Mộ Tuyết giúp đỡ như thế sao. Nhưng mà Mộ Tuyết cũng đã đưa khăn lụa cho ta, lại nhờ ta giúp hắn, tất nhiên sẽ phải có nguyên nhân!","Thôi được người bạn bè hãy nghe đây, ta sẽ nói cho ngươi nghe kế hoạch lần này của Côn Lôn","Ta đã hiểu! Cáo từ ")
	DelItem(376)
	Msg2Player("Biết được kế hoạch của Côn Lôn, quay về báo cáo Dương Hồ ")
	AddNote("Biết được kế hoạch của Côn Lôn, quay về báo cáo Dương Hồ ")
	SetTask(121,50) --设置任务变量为50
end
