--西南北区 成都府 路人18卖蜀绣的对话
--author: yuanlan	
--date: 2003/3/10
-- Update: Dan_Deng(2003-08-13)

function main(sel)
	UTask_tm = GetTask(2)
	if (UTask_tm == 10*256+20) then			--唐门十级任务过程中
		Talk(2, "", "Ta bán ở đây đều là hàng thêu Tứ Xuyên của danh gia Tôn Uyển. Cô ấy rất nổi tiếng ở phủ Thành Đô này, đường kim mũi chỉ rất khéo, đứng đầu cả phủ, Nhà cô ta ở gần quán trà Phù dung phia đông nam thành. ", "Đã là danh gia thêu, chắc hẳn trong nhà kim thêu không thiếu, có lẽ cô ấy ở đó có thể nghe được một số tin tức về Ma Vũ Châm.")
		AddNote("Tại chỗ Mai Nương được biết Danh gia thêu lụa Tứ Xuyên Tôn Uyển có đường kim mũi chỉ rất kỳ tài, ở gần quán trà Phù Dung phía đông nam thành. ")
		SetTask(2,10*256+30)
	elseif (UTask_tm == 10*256+30) then			--唐门十级任务过程中
		Talk(1, "", "Ta bán ở đây đều là hàng thêu Tứ Xuyên của danh gia Tôn Uyển. Cô ấy rất nổi tiếng ở phủ Thành Đô này, đường kim mũi chỉ rất khéo, đứng đầu cả phủ, Nhà cô ta ở gần quán trà Phù dung phia đông nam thành. ")
	elseif (random(0,1) == 0) then
		Talk(1,"","Người ở đâu đến vậy? Hàng thêu Tứ Xuyên này là 'Thục Trung Chi Bảo' của chúng ta, người thử nhìn xem, đường may hoàn chỉnh, đường cắt bóng nhoáng, chặt chẽ êm dịu, đây đúng là thủ công thượng hạng đó, mua một cái về làm kỷ niệm đi!")
	else
		Talk(1,"","Thích bộ 'phù dung lý ngư' không? Có thấy thêu giống y như thật không?")
	end
end;
